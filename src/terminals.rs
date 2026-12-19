use eframe::egui;
#[cfg(windows)]
fn launch(mode: usize) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let mut cmd = match mode {
        0 => { let mut c=Command::new("powershell.exe"); c.args(["-NoLogo","-NoProfile"]).creation_flags(CREATE_NEW_CONSOLE); c },
        1 => { let mut c=Command::new("powershell.exe"); c.args(["-NoProfile","-NonInteractive","-Command","Start-Process -FilePath powershell.exe -Verb RunAs -ArgumentList '-NoLogo','-NoProfile' -ErrorAction Stop"]).creation_flags(CREATE_NO_WINDOW); c },
        2 => { let mut c=Command::new("wsl.exe"); c.args(["--distribution","kali-linux","--cd","~"]).creation_flags(CREATE_NEW_CONSOLE); c },
        _ => return Err("Unknown terminal".into()),
    };
    cmd.spawn().map(|_|()).map_err(|e|e.to_string())
}
#[cfg(not(windows))]
fn launch(_: usize) -> Result<(), String> { Err("Terminal launch requires Windows".into()) }
pub fn ui(ui: &mut egui::Ui, status: &mut String) {
    ui.label("Interactive shells open in separate native console windows.");
    ui.label("Administrator PowerShell requires Windows UAC approval. Kali uses its configured default user.");
    for (i, name) in ["Open PowerShell", "Open Administrator PowerShell", "Open Kali WSL terminal"].iter().enumerate() {
        if ui.button(*name).clicked() {
            *status = match launch(i) { Ok(()) => format!("Launch requested: {name}. Check the console or UAC prompt."), Err(e) => format!("Launch failed: {e}") };
        }
    }
    ui.separator();
    ui.label(status.as_str());
    ui.label("Interactive shell commands are not recorded in Case Vault. WSL is not a malware isolation boundary.");
}
