# GRAVEMIND 4.6 DREADLOCK release candidate
Build on Windows: `cargo test`, then `cargo build --release`, then `target\release\gravemind.exe`.
Existing Kali WSL installation is reused. Operations discovers installed packages (not every executable), supports selected defensive workflows, streams output, saves job evidence and exports text. Package changes require existing noninteractive sudo authorization. Cancellation stops the Windows launcher; Linux commands may continue until the 300-second timeout. No arbitrary interactive terminal or full tool execution support. Use isolated VMs for malware execution. Windows compilation and WSL integration are unverified in the authoring environment. Existing 4.1 modules retained.

## 4.3 Terminal Center
Opens separate interactive Windows PowerShell, UAC-elevated PowerShell, or Kali WSL consoles. The main GUI stays at its existing privilege level. The elevated launcher reports launch request only, not UAC acceptance. Shell output is not embedded or captured. Windows runtime testing is required.

## 4.4 privilege comparison builds (Windows MSVC)
Run in a normal PowerShell session:

    cargo build --release --target-dir target-standard
    cargo build --release --features elevated --target-dir target-admin

Executables: `target-standard\release\gravemind.exe` and `target-admin\release\gravemind.exe`.
The elevated build requests administrator credentials or consent through Windows UAC on launch. The standard build inherits its caller's token; launch it from a non-elevated session for baseline testing. Neither bypasses policy. The sidebar identifies the build configuration, not the actual token. Use `whoami /all` in a PowerShell launched from each edition to inspect the inherited token. WSL Linux privileges are separate. Both builds use the existing per-user evidence database; alternate administrator credentials can change the user profile and WSL availability. Do not execute untrusted samples in either edition. The elevated edition increases the impact of any vulnerable tool or untrusted input; use only for approved tests. Existing functionality unchanged. Windows linking and UAC behavior not tested in authoring environment.

## 4.5 BLACKSEAL
New Privilege Assessment tab: current token, UAC registry policy, recent Security event metadata, normal RunAs elevation with child administrator membership check, SQLite history and text export. Use standard build for baseline. Child token details are displayed in its own console and are not captured; prompt visibility and Defender correlation are not automated. No bypass or policy changes. Windows runtime and compilation untested.

## 4.6 DREADLOCK
Software Exposure tab adds local Windows uninstall-registry inventory and analyst-selected CVE advisory review (NVD, CVSS, affected configurations, NVD KEV date, FIRST EPSS and vendor/patch references). Only the selected CVE identifier is sent to public services. Results are stored through the existing job database and can be exported as text. No automatic software-to-CVE matching, exploit enumeration or execution, OSV integration, or automatic patch verification. Registry inventory is not exhaustive. Compile and run `cargo test` on Windows; Cargo was unavailable during authoring. Prior modules retained without new runtime validation.
