#[cfg(windows)]
const PROBE: &str = r#"
$ErrorActionPreference='Stop'
$id=[Security.Principal.WindowsIdentity]::GetCurrent()
$p=[Security.Principal.WindowsPrincipal]::new($id)
'UTC: '+[DateTime]::UtcNow.ToString('o')
'Account: '+$id.Name
'SID: '+$id.User.Value
'Effective administrator: '+$p.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
& "$env:SystemRoot\System32\whoami.exe" /all
if ($LASTEXITCODE -ne 0) { throw 'whoami failed' }
'UAC policy (configured registry values):'
Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System' | Select-Object EnableLUA,ConsentPromptBehaviorAdmin,ConsentPromptBehaviorUser,PromptOnSecureDesktop,FilterAdministratorToken | Format-List | Out-String
try { Get-WinEvent -FilterHashtable @{LogName='Security';Id=4672,4688;StartTime=(Get-Date).AddMinutes(-10)} -MaxEvents 20 -ErrorAction Stop | Select-Object TimeCreated,Id,RecordId | Format-Table | Out-String } catch { 'Security event query unavailable or no matching events: '+$_.Exception.Message }
"#;
#[cfg(windows)]
fn ps(script:&str)->Result<String,String>{
 use std::os::windows::process::CommandExt;
 let root=std::env::var_os("SystemRoot").ok_or("SystemRoot unavailable")?;
 let exe=std::path::PathBuf::from(root).join("System32/WindowsPowerShell/v1.0/powershell.exe");
 let o=std::process::Command::new(exe).args(["-NoProfile","-NonInteractive","-Command",script]).creation_flags(0x08000000).output().map_err(|e|e.to_string())?;
 let s=format!("{}\n{}",String::from_utf8_lossy(&o.stdout),String::from_utf8_lossy(&o.stderr));
 if o.status.success(){Ok(s)}else{Err(format!("{}: {s}",o.status))}
}
#[cfg(windows)]
pub fn inspect()->Result<String,String>{ps(PROBE)}
#[cfg(windows)]
pub fn elevate()->Result<String,String>{
 let before=inspect()?;
 // Fixed read-only child probe, displayed in its own console. No writable script or user-controlled arguments.
 let script=r#"$ErrorActionPreference='Stop'; $exe=Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'; $probe='$p=[Security.Principal.WindowsPrincipal]::new([Security.Principal.WindowsIdentity]::GetCurrent()); whoami /all; if ($p.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { exit 0 } else { exit 3 }'; $encoded=[Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes($probe)); $child=Start-Process -FilePath $exe -Verb RunAs -ArgumentList @('-NoProfile','-EncodedCommand',$encoded) -Wait -PassThru -ErrorAction Stop; 'Child exit code: '+$child.ExitCode; if ($child.ExitCode -ne 0) { throw 'Elevated token validation failed' }; 'Child confirmed effective administrator membership. Prompt visibility not measured.'"#;
 match ps(script){Ok(after)=>Ok(format!("BEFORE:\n{before}\nELEVATION RESULT:\n{after}")),Err(e)=>Err(format!("BEFORE:\n{before}\nELEVATION FAILED OR CANCELLED:\n{e}"))}
}
#[cfg(not(windows))]
pub fn inspect()->Result<String,String>{Err("Windows required".into())}
#[cfg(not(windows))]
pub fn elevate()->Result<String,String>{Err("Windows required".into())}
