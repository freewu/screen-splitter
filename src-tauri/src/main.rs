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
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
    }
    unsafe {
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}
