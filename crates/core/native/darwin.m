// macOS native helpers: monitor/window enumeration, AX snapping and a global
// mouse monitor that detects completed window drags.

#import <Cocoa/Cocoa.h>
#import <ApplicationServices/ApplicationServices.h>
#import <CoreGraphics/CoreGraphics.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <dispatch/dispatch.h>

extern void ss_darwin_drag_event(char *json);

static void runOnMainSync(dispatch_block_t block) {
    if ([NSThread isMainThread]) {
        block();
    } else {
        dispatch_sync(dispatch_get_main_queue(), block);
    }
}

static char *nsObjectToJSON(id obj) {
    if (!obj) return strdup("[]");
    NSError *err = nil;
    NSData *data = [NSJSONSerialization dataWithJSONObject:obj options:0 error:&err];
    if (!data) return strdup("[]");
    NSString *s = [[NSString alloc] initWithData:data encoding:NSUTF8StringEncoding];
    if (!s) return strdup("[]");
    return strdup(s.UTF8String);
}

void ss_darwin_free(char *p) {
    if (p) free(p);
}

static NSMutableDictionary *g_iconCache = nil;

static NSString *iconDataURLForApp(NSRunningApplication *app) {
    if (!app) return @"";
    if (!g_iconCache) g_iconCache = [NSMutableDictionary dictionary];
    NSString *key = app.bundleIdentifier;
    if (key.length == 0) key = app.localizedName;
    if (key.length == 0) key = [NSString stringWithFormat:@"pid-%d", app.processIdentifier];
    NSString *cached = g_iconCache[key];
    if (cached) return cached;
    NSImage *image = app.icon;
    if (!image) return @"";
    NSBitmapImageRep *rep = [[NSBitmapImageRep alloc]
        initWithBitmapDataPlanes:NULL
                      pixelsWide:32
                      pixelsHigh:32
                   bitsPerSample:8
                 samplesPerPixel:4
                        hasAlpha:YES
                        isPlanar:NO
                  colorSpaceName:NSCalibratedRGBColorSpace
                     bytesPerRow:0
                    bitsPerPixel:0];
    if (!rep) return @"";
    NSGraphicsContext *ctx = [NSGraphicsContext graphicsContextWithBitmapImageRep:rep];
    if (!ctx) return @"";
    [NSGraphicsContext saveGraphicsState];
    [NSGraphicsContext setCurrentContext:ctx];
    [image drawInRect:NSMakeRect(0, 0, 32, 32)
             fromRect:NSZeroRect
            operation:NSCompositingOperationSourceOver
             fraction:1.0];
    [NSGraphicsContext restoreGraphicsState];
    NSData *png = [rep representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
    if (!png) return @"";
    NSString *url = [@"data:image/png;base64," stringByAppendingString:[png base64EncodedStringWithOptions:0]];
    if (g_iconCache.count > 256) [g_iconCache removeAllObjects];
    g_iconCache[key] = url;
    return url;
}

char *ss_darwin_monitors_json(void) {
    __block char *result = NULL;
    runOnMainSync(^{
        @autoreleasepool {
            NSArray<NSScreen *> *screens = [NSScreen screens];
            if (screens.count == 0) {
                result = strdup("[]");
                return;
            }
            CGFloat primaryH = screens.firstObject.frame.size.height;
            NSMutableArray *arr = [NSMutableArray array];
            for (NSScreen *screen in screens) {
                NSRect f = screen.frame;          // Cocoa coords, bottom-left origin
                NSRect vf = screen.visibleFrame;  // work area, Cocoa coords
                // Convert to top-left origin global coordinates (AX/CG convention).
                NSRect bounds = NSMakeRect(f.origin.x, primaryH - (f.origin.y + f.size.height), f.size.width, f.size.height);
                NSRect work = NSMakeRect(vf.origin.x, primaryH - (vf.origin.y + vf.size.height), vf.size.width, vf.size.height);
                NSNumber *num = screen.deviceDescription[@"NSScreenNumber"];
                CGDirectDisplayID did = num ? [num unsignedIntValue] : 0;
                NSString *uuidStr = nil;
                CFUUIDRef uuid = CGDisplayCreateUUIDFromDisplayID(did);
                if (uuid) {
                    CFStringRef cf = CFUUIDCreateString(NULL, uuid);
                    if (cf) {
                        uuidStr = [NSString stringWithString:(__bridge NSString *)cf];
                        CFRelease(cf);
                    }
                    CFRelease(uuid);
                }
                if (uuidStr.length == 0) uuidStr = [NSString stringWithFormat:@"displays-%u", (unsigned)did];
                NSString *name = screen.localizedName;
                if (name.length == 0) name = @"显示器";
                NSDictionary *d = @{
                    @"id": uuidStr,
                    @"name": name,
                    @"primary": @(screen == screens.firstObject),
                    @"rect": @[@((int)lround(work.origin.x)), @((int)lround(work.origin.y)), @((int)lround(work.size.width)), @((int)lround(work.size.height))],
                    @"bounds": @[@((int)lround(bounds.origin.x)), @((int)lround(bounds.origin.y)), @((int)lround(bounds.size.width)), @((int)lround(bounds.size.height))],
                    @"scale": @(screen.backingScaleFactor),
                };
                [arr addObject:d];
            }
            result = nsObjectToJSON(arr);
        }
    });
    return result;
}

static BOOL axGetFrame(AXUIElementRef win, CGPoint *pos, CGSize *size) {
    CFTypeRef pRef = NULL;
    CFTypeRef sRef = NULL;
    BOOL ok = NO;
    if (AXUIElementCopyAttributeValue(win, kAXPositionAttribute, &pRef) == kAXErrorSuccess && pRef) {
        CGPoint p = CGPointZero;
        if (AXValueGetValue((AXValueRef)pRef, kAXValueCGPointType, &p)) {
            if (pos) *pos = p;
            ok = YES;
        }
        CFRelease(pRef);
    }
    if (AXUIElementCopyAttributeValue(win, kAXSizeAttribute, &sRef) == kAXErrorSuccess && sRef) {
        CGSize s = CGSizeZero;
        if (AXValueGetValue((AXValueRef)sRef, kAXValueCGSizeType, &s)) {
            if (size) *size = s;
        } else {
            ok = NO;
        }
        CFRelease(sRef);
    } else {
        ok = NO;
    }
    return ok;
}

char *ss_darwin_windows_json(void) {
    if (!AXIsProcessTrusted()) return strdup("[]");
    __block char *result = NULL;
    runOnMainSync(^{
        @autoreleasepool {
            NSMutableArray *arr = [NSMutableArray array];
            pid_t own = getpid();
            NSArray<NSRunningApplication *> *apps = [[NSWorkspace sharedWorkspace] runningApplications];
            for (NSRunningApplication *app in apps) {
                if (app.terminated) continue;
                if (app.activationPolicy != NSApplicationActivationPolicyRegular) continue;
                pid_t pid = app.processIdentifier;
                if (pid == own || pid <= 0) continue;
                AXUIElementRef appEl = AXUIElementCreateApplication(pid);
                if (!appEl) continue;
                AXUIElementSetMessagingTimeout(appEl, 0.25);
                CFTypeRef winsRef = NULL;
                AXError err = AXUIElementCopyAttributeValue(appEl, kAXWindowsAttribute, &winsRef);
                if (err == kAXErrorSuccess && winsRef && CFGetTypeID(winsRef) == CFArrayGetTypeID()) {
                    NSArray *wins = (__bridge NSArray *)winsRef;
                    NSString *appName = app.localizedName ?: @"";
                    NSString *icon = iconDataURLForApp(app);
                    for (NSUInteger idx = 0; idx < wins.count; idx++) {
                        AXUIElementRef win = (__bridge AXUIElementRef)[wins objectAtIndex:idx];
                        CGPoint pos = CGPointZero;
                        CGSize size = CGSizeZero;
                        if (!axGetFrame(win, &pos, &size)) continue;
                        if (size.width < 40 || size.height < 20) continue;
                        CFTypeRef titleRef = NULL;
                        NSString *title = @"";
                        if (AXUIElementCopyAttributeValue(win, kAXTitleAttribute, &titleRef) == kAXErrorSuccess && titleRef) {
                            if (CFGetTypeID(titleRef) == CFStringGetTypeID()) {
                                title = [NSString stringWithString:(__bridge NSString *)titleRef];
                            }
                            CFRelease(titleRef);
                        }
                        title = [title stringByTrimmingCharactersInSet:[NSCharacterSet whitespaceAndNewlineCharacterSet]];
                        if (title.length == 0) title = appName;
                        if (title.length == 0) continue;
                        Boolean minimized = false;
                        CFTypeRef minRef = NULL;
                        if (AXUIElementCopyAttributeValue(win, kAXMinimizedAttribute, &minRef) == kAXErrorSuccess && minRef) {
                            if (CFGetTypeID(minRef) == CFBooleanGetTypeID()) {
                                minimized = CFBooleanGetValue((CFBooleanRef)minRef);
                            }
                            CFRelease(minRef);
                        }
                        NSString *wid = [NSString stringWithFormat:@"%d:%lu", (int)pid, (unsigned long)idx];
                        NSDictionary *d = @{
                            @"id": wid,
                            @"pid": @(pid),
                            @"title": title,
                            @"app": appName,
                            @"icon": icon ?: @"",
                            @"rect": @[@((int)lround(pos.x)), @((int)lround(pos.y)), @((int)lround(size.width)), @((int)lround(size.height))],
                            @"minimized": @(minimized ? YES : NO),
                        };
                        [arr addObject:d];
                    }
                }
                if (winsRef) CFRelease(winsRef);
                CFRelease(appEl);
            }
            result = nsObjectToJSON(arr);
        }
    });
    return result;
}

static int setAXWindowFrame(AXUIElementRef win, int x, int y, int w, int h) {
    // Restore if minimized.
    CFTypeRef minRef = NULL;
    if (AXUIElementCopyAttributeValue(win, kAXMinimizedAttribute, &minRef) == kAXErrorSuccess && minRef) {
        if (CFGetTypeID(minRef) == CFBooleanGetTypeID() && CFBooleanGetValue((CFBooleanRef)minRef)) {
            AXUIElementSetAttributeValue(win, kAXMinimizedAttribute, kCFBooleanFalse);
        }
        CFRelease(minRef);
    }
    // Leave native fullscreen if active.
    CFTypeRef fsRef = NULL;
    if (AXUIElementCopyAttributeValue(win, CFSTR("AXFullScreen"), &fsRef) == kAXErrorSuccess && fsRef) {
        if (CFGetTypeID(fsRef) == CFBooleanGetTypeID() && CFBooleanGetValue((CFBooleanRef)fsRef)) {
            AXUIElementSetAttributeValue(win, CFSTR("AXFullScreen"), kCFBooleanFalse);
        }
        CFRelease(fsRef);
    }
    CGPoint pt = CGPointMake(x, y);
    CGSize sz = CGSizeMake(w, h);
    AXValueRef posVal = AXValueCreate(kAXValueCGPointType, &pt);
    AXValueRef sizeVal = AXValueCreate(kAXValueCGSizeType, &sz);
    if (!posVal || !sizeVal) {
        if (posVal) CFRelease(posVal);
        if (sizeVal) CFRelease(sizeVal);
        return 5;
    }
    // Resize, move, then repeat: some apps clamp the opposite axis after one set.
    AXError eSize = AXUIElementSetAttributeValue(win, kAXSizeAttribute, sizeVal);
    AXError ePos = AXUIElementSetAttributeValue(win, kAXPositionAttribute, posVal);
    AXUIElementSetAttributeValue(win, kAXSizeAttribute, sizeVal);
    AXUIElementSetAttributeValue(win, kAXPositionAttribute, posVal);
    CFRelease(posVal);
    CFRelease(sizeVal);
    AXUIElementPerformAction(win, kAXRaiseAction);
    if (eSize != kAXErrorSuccess && ePos != kAXErrorSuccess) return 4;
    return 0;
}

int ss_darwin_snap(const char *windowId, int x, int y, int w, int h) {
    @autoreleasepool {
        if (!windowId) return 1;
        NSString *s = [NSString stringWithUTF8String:windowId];
        NSArray<NSString *> *parts = [s componentsSeparatedByString:@":"];
        if (parts.count < 2) return 1;
        pid_t pid = (pid_t)[parts[0] intValue];
        NSInteger idx = [parts[1] integerValue];
        if (pid <= 0 || idx < 0) return 1;
        AXUIElementRef appEl = AXUIElementCreateApplication(pid);
        if (!appEl) return 2;
        AXUIElementSetMessagingTimeout(appEl, 0.5);
        CFTypeRef winsRef = NULL;
        if (AXUIElementCopyAttributeValue(appEl, kAXWindowsAttribute, &winsRef) != kAXErrorSuccess || !winsRef) {
            CFRelease(appEl);
            return 3;
        }
        int rc = 3;
        NSArray *wins = (__bridge NSArray *)winsRef;
        if ((NSUInteger)idx < wins.count) {
            AXUIElementRef win = (__bridge AXUIElementRef)[wins objectAtIndex:(NSUInteger)idx];
            rc = setAXWindowFrame(win, x, y, w, h);
        }
        CFRelease(winsRef);
        CFRelease(appEl);
        return rc;
    }
}

int ss_darwin_trusted(void) {
    return AXIsProcessTrusted() ? 1 : 0;
}

void ss_darwin_request_trusted(void) {
    @autoreleasepool {
        NSDictionary *opts = @{(__bridge NSString *)kAXTrustedCheckOptionPrompt: @YES};
        AXIsProcessTrustedWithOptions((__bridge CFDictionaryRef)opts);
    }
}

#pragma mark - Drag monitor

static id g_mouseMonitor = nil;
static BOOL g_dragActive = NO;
static pid_t g_dragPid = 0;
static CGWindowID g_dragWindowNumber = 0;
static CGRect g_dragStartBounds = {{0, 0}, {0, 0}};
static CGPoint g_dragStartPoint = {0, 0};

static CGPoint topLeftPointForEvent(NSEvent *event) {
    NSPoint p = event.locationInWindow; // screen coordinates, bottom-left origin
    NSArray<NSScreen *> *screens = [NSScreen screens];
    CGFloat primaryH = screens.count > 0 ? screens.firstObject.frame.size.height : 0;
    return CGPointMake(p.x, primaryH - p.y);
}

static BOOL currentBoundsForWindow(CGWindowID number, CGRect *out) {
    CFArrayRef infoRef = CGWindowListCopyWindowInfo(kCGWindowListOptionIncludingWindow, number);
    if (!infoRef) return NO;
    NSArray *list = CFBridgingRelease(infoRef);
    BOOL found = NO;
    for (NSDictionary *d in list) {
        NSNumber *num = d[(__bridge NSString *)kCGWindowNumber];
        if (num && [num unsignedIntValue] == number) {
            CGRect r;
            if (CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)d[(__bridge NSString *)kCGWindowBounds], &r)) {
                *out = r;
                found = YES;
            }
            break;
        }
    }
    return found;
}

static BOOL findAXWindowIndex(pid_t pid, CGRect target, NSInteger *outIdx) {
    AXUIElementRef appEl = AXUIElementCreateApplication(pid);
    if (!appEl) return NO;
    AXUIElementSetMessagingTimeout(appEl, 0.25);
    CFTypeRef winsRef = NULL;
    BOOL found = NO;
    if (AXUIElementCopyAttributeValue(appEl, kAXWindowsAttribute, &winsRef) == kAXErrorSuccess && winsRef) {
        NSArray *wins = (__bridge NSArray *)winsRef;
        double best = 1e9;
        NSInteger bi = -1;
        for (NSUInteger i = 0; i < wins.count; i++) {
            AXUIElementRef w = (__bridge AXUIElementRef)[wins objectAtIndex:i];
            CGPoint p = CGPointZero;
            CGSize s = CGSizeZero;
            if (!axGetFrame(w, &p, &s)) continue;
            double d = fabs(p.x - target.origin.x) + fabs(p.y - target.origin.y) +
                       fabs(s.width - target.size.width) + fabs(s.height - target.size.height);
            if (d < best) {
                best = d;
                bi = (NSInteger)i;
            }
        }
        if (bi >= 0 && best < 160.0) {
            *outIdx = bi;
            found = YES;
        }
        CFRelease(winsRef);
    }
    CFRelease(appEl);
    return found;
}

static void handleMouseDown(NSEvent *event) {
    g_dragActive = NO;
    g_dragPid = 0;
    g_dragWindowNumber = 0;
    CGPoint pt = topLeftPointForEvent(event);
    g_dragStartPoint = pt;
    CFArrayRef infoRef = CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly, kCGNullWindowID);
    if (!infoRef) return;
    NSArray *list = CFBridgingRelease(infoRef);
    pid_t own = getpid();
    for (NSDictionary *d in list) {
        NSNumber *layer = d[(__bridge NSString *)kCGWindowLayer];
        if (layer && [layer intValue] != 0) continue;
        NSNumber *owner = d[(__bridge NSString *)kCGWindowOwnerPID];
        if (!owner || (pid_t)[owner intValue] == own) continue;
        NSNumber *alpha = d[(__bridge NSString *)kCGWindowAlpha];
        if (alpha && [alpha doubleValue] <= 0.01) continue;
        NSNumber *num = d[(__bridge NSString *)kCGWindowNumber];
        if (!num) continue;
        CGRect r;
        if (!CGRectMakeWithDictionaryRepresentation((__bridge CFDictionaryRef)d[(__bridge NSString *)kCGWindowBounds], &r)) continue;
        if (!CGRectContainsPoint(r, pt)) continue;
        g_dragActive = YES;
        g_dragPid = (pid_t)[owner intValue];
        g_dragWindowNumber = (CGWindowID)[num unsignedIntValue];
        g_dragStartBounds = r;
        break;
    }
}

static void handleMouseUp(NSEvent *event) {
    if (!g_dragActive) return;
    g_dragActive = NO;
    CGPoint pt = topLeftPointForEvent(event);
    if (fabs(pt.x - g_dragStartPoint.x) < 8 && fabs(pt.y - g_dragStartPoint.y) < 8) return;
    CGRect cur;
    if (!currentBoundsForWindow(g_dragWindowNumber, &cur)) return;
    double moved = fabs(cur.origin.x - g_dragStartBounds.origin.x) +
                   fabs(cur.origin.y - g_dragStartBounds.origin.y) +
                   fabs(cur.size.width - g_dragStartBounds.size.width) +
                   fabs(cur.size.height - g_dragStartBounds.size.height);
    if (moved < 5.0) return; // window did not actually move: not a window drag
    if (!AXIsProcessTrusted()) return;
    NSInteger idx = -1;
    if (!findAXWindowIndex(g_dragPid, cur, &idx)) return;
    NSDictionary *payload = @{
        @"id": [NSString stringWithFormat:@"%d:%ld", (int)g_dragPid, (long)idx],
        @"x": @((int)lround(cur.origin.x)),
        @"y": @((int)lround(cur.origin.y)),
        @"w": @((int)lround(cur.size.width)),
        @"h": @((int)lround(cur.size.height)),
        @"cx": @((int)lround(pt.x)),
        @"cy": @((int)lround(pt.y)),
    };
    char *json = nsObjectToJSON(payload);
    if (json) ss_darwin_drag_event(json);
}

void ss_darwin_start_drag_monitor(void) {
    runOnMainSync(^{
        if (g_mouseMonitor != nil) return;
        NSEventMask mask = NSEventMaskLeftMouseDown | NSEventMaskLeftMouseUp;
        g_mouseMonitor = [NSEvent addGlobalMonitorForEventsMatchingMask:mask
                                                                 handler:^(NSEvent *event) {
            if (event.type == NSEventTypeLeftMouseDown) {
                handleMouseDown(event);
            } else if (event.type == NSEventTypeLeftMouseUp) {
                handleMouseUp(event);
            }
        }];
    });
}
