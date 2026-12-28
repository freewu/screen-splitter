use crate::model::{Layout, Monitor, MonitorState, Rect, Zone};

pub const MIN_ZONES: u32 = 2;
pub const MAX_ZONES: u32 = 16;
pub const GRID_FILL_TOP_MORE: &str = "top-more";
pub const GRID_FILL_BOTTOM_MORE: &str = "bottom-more";
pub const TYPES: [&str; 7] = [
    "grid",
    "columns",
    "rows",
    "main-left",
    "main-right",
    "main-top",
    "main-bottom",
];

pub fn default_layout() -> Layout {
    Layout {
        kind: "grid".into(),
        count: 4,
        ratio: 0.6,
        fill: None,
    }
}

pub fn normalize(mut l: Layout) -> Result<Layout, String> {
    if l.kind.is_empty() {
        l.kind = "grid".into();
    }
    if !TYPES.contains(&l.kind.as_str()) {
        return Err(format!("未知的分屏方式: {}", l.kind));
    }
    if l.count == 0 {
        l.count = 4;
    }
    l.count = l.count.clamp(MIN_ZONES, MAX_ZONES);
    if !l.ratio.is_finite() {
        l.ratio = 0.6;
    }
    l.ratio = l.ratio.clamp(0.2, 0.8);
    l.fill = match l.fill.as_deref() {
        Some(GRID_FILL_TOP_MORE) => Some(GRID_FILL_TOP_MORE.into()),
        Some(GRID_FILL_BOTTOM_MORE) => Some(GRID_FILL_BOTTOM_MORE.into()),
        _ => None,
    };
    Ok(l)
}

pub fn needs_ratio(kind: &str) -> bool {
    matches!(
        kind,
        "main-left" | "main-right" | "main-top" | "main-bottom"
    )
}

struct Span {
    start: i32,
    length: i32,
}

fn spans(origin: i32, total: i32, n: i32) -> Vec<Span> {
    if n <= 0 {
        return Vec::new();
    }
    (0..n)
        .map(|i| {
            let a = origin + total * i / n;
            let b = origin + total * (i + 1) / n;
            Span {
                start: a,
                length: b - a,
            }
        })
        .collect()
}

fn columns(area: Rect, n: u32) -> Vec<Rect> {
    spans(area.x, area.w, n as i32)
        .into_iter()
        .map(|s| Rect {
            x: s.start,
            y: area.y,
            w: s.length,
            h: area.h,
        })
        .collect()
}

fn rows(area: Rect, n: u32) -> Vec<Rect> {
    spans(area.y, area.h, n as i32)
        .into_iter()
        .map(|s| Rect {
            x: area.x,
            y: s.start,
            w: area.w,
            h: s.length,
        })
        .collect()
}

fn best_grid(n: u32, aspect: f64) -> (u32, u32) {
    let aspect = if aspect <= 0.0 { 16.0 / 9.0 } else { aspect };
    let mut best_cost = f64::INFINITY;
    let (mut rows_n, mut cols_n) = (1u32, n);
    for r in 1..=n {
        let c = n.div_ceil(r).max(1);
        let waste = (r * c - n) as f64;
        let cell_aspect = aspect * r as f64 / c as f64;
        let cost = cell_aspect.ln().abs() + 0.4 * waste;
        if cost < best_cost - 1e-9 {
            best_cost = cost;
            rows_n = r;
            cols_n = c;
        }
    }
    (rows_n, cols_n)
}

/// Cell count of each grid row: rows split the zones as evenly as possible,
/// with `bottom_more` deciding which rows take the extra cell(s).
fn grid_row_cells(n: u32, rows_n: u32, bottom_more: bool) -> Vec<u32> {
    let rows_n = rows_n.max(1);
    let base = n / rows_n;
    let extra = n % rows_n;
    (0..rows_n)
        .map(|i| {
            let takes_extra = if bottom_more {
                i >= rows_n - extra
            } else {
                i < extra
            };
            base + u32::from(takes_extra)
        })
        .collect()
}

fn grid(area: Rect, n: u32, bottom_more: bool) -> Vec<Rect> {
    let (rows_n, cols_n) = best_grid(n, area.w as f64 / area.h.max(1) as f64);
    let ys = spans(area.y, area.h, rows_n as i32);
    let cells_per_row = grid_row_cells(n, rows_n, bottom_more);
    let mut out = Vec::with_capacity(n as usize);
    for (y, cells) in ys.iter().zip(cells_per_row) {
        let cells = cells.min(cols_n).max(1);
        for s in spans(area.x, area.w, cells as i32) {
            out.push(Rect {
                x: s.start,
                y: y.start,
                w: s.length,
                h: y.length,
            });
        }
    }
    out
}

fn main_axis(area: Rect, n: u32, ratio: f64, vertical: bool, reverse: bool) -> Vec<Rect> {
    let n = n.max(2);
    let dim = if vertical { area.h } else { area.w };
    let mut main_len = (dim as f64 * ratio).round() as i32;
    if main_len < 1 {
        main_len = 1;
    }
    if main_len > dim - 1 {
        main_len = dim - 1;
    }
    let side_dim = dim - main_len;
    let side = if vertical {
        columns(
            Rect {
                x: area.x,
                y: area.y,
                w: area.w,
                h: side_dim,
            },
            n - 1,
        )
    } else {
        rows(
            Rect {
                x: area.x,
                y: area.y,
                w: side_dim,
                h: area.h,
            },
            n - 1,
        )
    };
    let main = if vertical {
        if reverse {
            Rect {
                x: area.x,
                y: area.y + area.h - main_len,
                w: area.w,
                h: main_len,
            }
        } else {
            Rect {
                x: area.x,
                y: area.y,
                w: area.w,
                h: main_len,
            }
        }
    } else if reverse {
        Rect {
            x: area.x + area.w - main_len,
            y: area.y,
            w: main_len,
            h: area.h,
        }
    } else {
        Rect {
            x: area.x,
            y: area.y,
            w: main_len,
            h: area.h,
        }
    };
    let mut out = Vec::with_capacity(n as usize);
    if reverse {
        out.extend(side);
        out.push(main);
    } else {
        out.push(main);
        out.extend(side);
    }
    out
}

fn main_left(area: Rect, n: u32, ratio: f64) -> Vec<Rect> {
    let n = n.max(2);
    let mut main_w = (area.w as f64 * ratio).round() as i32;
    if main_w < 1 {
        main_w = 1;
    }
    if main_w > area.w - 1 {
        main_w = area.w - 1;
    }
    let side = rows(
        Rect {
            x: area.x + main_w,
            y: area.y,
            w: area.w - main_w,
            h: area.h,
        },
        n - 1,
    );
    let mut out = Vec::with_capacity(n as usize);
    out.push(Rect {
        x: area.x,
        y: area.y,
        w: main_w,
        h: area.h,
    });
    out.extend(side);
    out
}

fn main_right(area: Rect, n: u32, ratio: f64) -> Vec<Rect> {
    let n = n.max(2);
    let mut main_w = (area.w as f64 * ratio).round() as i32;
    if main_w < 1 {
        main_w = 1;
    }
    if main_w > area.w - 1 {
        main_w = area.w - 1;
    }
    let side = rows(
        Rect {
            x: area.x,
            y: area.y,
            w: area.w - main_w,
            h: area.h,
        },
        n - 1,
    );
    let mut out: Vec<Rect> = side;
    out.push(Rect {
        x: area.x + area.w - main_w,
        y: area.y,
        w: main_w,
        h: area.h,
    });
    out
}

fn main_top(area: Rect, n: u32, ratio: f64) -> Vec<Rect> {
    let n = n.max(2);
    let mut main_h = (area.h as f64 * ratio).round() as i32;
    if main_h < 1 {
        main_h = 1;
    }
    if main_h > area.h - 1 {
        main_h = area.h - 1;
    }
    let bottom = columns(
        Rect {
            x: area.x,
            y: area.y + main_h,
            w: area.w,
            h: area.h - main_h,
        },
        n - 1,
    );
    let mut out = Vec::with_capacity(n as usize);
    out.push(Rect {
        x: area.x,
        y: area.y,
        w: area.w,
        h: main_h,
    });
    out.extend(bottom);
    out
}

fn main_bottom(area: Rect, n: u32, ratio: f64) -> Vec<Rect> {
    let n = n.max(2);
    let mut main_h = (area.h as f64 * ratio).round() as i32;
    if main_h < 1 {
        main_h = 1;
    }
    if main_h > area.h - 1 {
        main_h = area.h - 1;
    }
    let top = columns(
        Rect {
            x: area.x,
            y: area.y,
            w: area.w,
            h: area.h - main_h,
        },
        n - 1,
    );
    let mut out: Vec<Rect> = top;
    out.push(Rect {
        x: area.x,
        y: area.y + area.h - main_h,
        w: area.w,
        h: main_h,
    });
    out
}

pub fn zones(layout: &Layout, area: Rect) -> Vec<Zone> {
    let l = normalize(layout.clone()).unwrap_or_default();
    if area.w < 1 || area.h < 1 {
        return Vec::new();
    }
    let _ = main_axis;
    let rects = match l.kind.as_str() {
        "columns" => columns(area, l.count),
        "rows" => rows(area, l.count),
        "main-left" => main_left(area, l.count, l.ratio),
        "main-right" => main_right(area, l.count, l.ratio),
        "main-top" => main_top(area, l.count, l.ratio),
        "main-bottom" => main_bottom(area, l.count, l.ratio),
        _ => grid(
            area,
            l.count,
            l.fill.as_deref() == Some(GRID_FILL_BOTTOM_MORE),
        ),
    };
    rects
        .into_iter()
        .enumerate()
        .map(|(i, rect)| Zone { index: i, rect })
        .collect()
}

pub fn zone_at(zones: &[Zone], x: i32, y: i32) -> Option<usize> {
    zones
        .iter()
        .find(|z| z.rect.contains(x, y))
        .map(|z| z.index)
}

pub fn monitor_at(monitors: &[Monitor], x: i32, y: i32) -> Option<usize> {
    monitors
        .iter()
        .position(|m| m.rect.contains(x, y) || m.bounds.contains(x, y))
}

pub fn monitor_state(monitor: Monitor, layout: Layout) -> MonitorState {
    let zones = zones(&layout, monitor.rect);
    MonitorState {
        monitor,
        layout,
        zones,
        enabled: true,
        show_guides: true,
        guide_color: crate::config::DEFAULT_GUIDE_COLOR.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_defaults_and_clamps() {
        let l = normalize(Layout {
            kind: "".into(),
            count: 0,
            ratio: 0.1,
            fill: None,
        })
        .unwrap();
        assert_eq!(l.kind, "grid");
        assert_eq!(l.count, 4);
        assert!((l.ratio - 0.2).abs() < 1e-9);

        let l = normalize(Layout {
            kind: "columns".into(),
            count: 99,
            ratio: 0.9,
            fill: None,
        })
        .unwrap();
        assert_eq!(l.count, 16);
        assert!((l.ratio - 0.8).abs() < 1e-9);

        assert!(normalize(Layout {
            kind: "nope".into(),
            count: 4,
            ratio: 0.6,
            fill: None,
        })
        .is_err());
    }

    #[test]
    fn columns_rows_grid_cover_area() {
        let area = Rect {
            x: 10,
            y: 20,
            w: 1920,
            h: 1080,
        };
        for kind in TYPES {
            for count in 2..=16 {
                let l = Layout {
                    kind: kind.into(),
                    count,
                    ratio: 0.6,
                    fill: None,
                };
                let zs = zones(&l, area);
                assert!(!zs.is_empty(), "{kind} {count}");
                let sum_area: i32 = zs.iter().map(|z| z.rect.w * z.rect.h).sum();
                assert_eq!(sum_area, area.w * area.h, "{kind} {count}");
                for z in &zs {
                    assert!(z.rect.x >= area.x && z.rect.y >= area.y);
                    assert!(z.rect.x + z.rect.w <= area.x + area.w);
                    assert!(z.rect.y + z.rect.h <= area.y + area.h);
                }
            }
        }
    }

    #[test]
    fn zone_lookup() {
        let area = Rect {
            x: 0,
            y: 0,
            w: 1000,
            h: 500,
        };
        let l = Layout {
            kind: "columns".into(),
            count: 2,
            ratio: 0.6,
            fill: None,
        };
        let zs = zones(&l, area);
        assert_eq!(zone_at(&zs, 10, 10), Some(0));
        assert_eq!(zone_at(&zs, 600, 10), Some(1));
        assert_eq!(zone_at(&zs, 1200, 10), None);
    }

    #[test]
    fn grid_odd_count_switches_heavier_row() {
        let area = Rect {
            x: 0,
            y: 0,
            w: 1920,
            h: 1080,
        };
        let rows_of = |fill: Option<&str>| {
            let l = Layout {
                kind: "grid".into(),
                count: 5,
                ratio: 0.6,
                fill: fill.map(str::to_string),
            };
            let zs = zones(&l, area);
            assert_eq!(zs.len(), 5);
            let top = zs[0].rect.y;
            let bottom = zs.iter().map(|z| z.rect.y).max().unwrap();
            (
                zs.iter().filter(|z| z.rect.y == top).count(),
                zs.iter().filter(|z| z.rect.y == bottom).count(),
            )
        };
        assert_eq!(rows_of(None), (3, 2));
        assert_eq!(rows_of(Some(GRID_FILL_TOP_MORE)), (3, 2));
        assert_eq!(rows_of(Some(GRID_FILL_BOTTOM_MORE)), (2, 3));
        // Unknown values fall back to the default (top-heavy) layout.
        assert_eq!(rows_of(Some("sideways")), (3, 2));
    }
}
