// Always build the Windows binary as a GUI-subsystem app. If debug builds used
// the console subsystem, enabling autostart from `just dev` would register the
// console exe and a terminal window would pop up at login; closing that
// terminal would also kill the tray app. Debug logs are kept by re-attaching
// to the parent terminal below.
#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    #[cfg(all(windows, debug_assertions))]
    attach_parent_console();
    screen_splitter_lib::run();
}

/// GUI-subsystem debug builds still print logs to the terminal that launched
/// them (`just dev` / `cargo run`) by attaching to its console.
#[cfg(all(windows, debug_assertions))]
fn attach_parent_console() {
    use std::fs::OpenOptions;
    use std::os::windows::io::AsRawHandle;

    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    const STD_OUTPUT_HANDLE: u32 = -11i32 as u32;
    const STD_ERROR_HANDLE: u32 = -12i32 as u32;

    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
        fn SetStdHandle(n_std_handle: u32, h_handle: *mut core::ffi::c_void) -> i32;
    }

    // No parent console when launched by the OS autostart entry or Explorer:
    // attaching fails harmlessly and no terminal window is created.
    if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } == 0 {
        return;
    }
    // A GUI-subsystem process starts without std handles, so stdout/stderr
    // stay invisible even after attaching. Bind them to the console device so
    // `just dev` logs and panic messages reach the launching terminal.
    if let Ok(console) = OpenOptions::new().read(true).write(true).open("CONOUT$") {
        let handle = console.as_raw_handle();
        unsafe {
            SetStdHandle(STD_OUTPUT_HANDLE, handle);
            SetStdHandle(STD_ERROR_HANDLE, handle);
        }
        // Keep the console handle open for the rest of the process lifetime.
        std::mem::forget(console);
    }
}
