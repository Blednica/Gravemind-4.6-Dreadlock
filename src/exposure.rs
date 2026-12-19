//! Read-only inventory and analyst-selected vulnerability lookup.
use serde_json::Value;
use std::time::Duration;

pub fn inventory() -> Result<String,String> {
    let script = r#"$ErrorActionPreference='Stop'; $paths=@('HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*','HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*','HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\*'); $rows=@(Get-ItemProperty -Path $paths -ErrorAction SilentlyContinue | Where-Object DisplayName | Select-Object DisplayName,DisplayVersion,Publisher,PSPath | Sort-Object DisplayName,DisplayVersion -Unique); ConvertTo-Json -InputObject $rows -Depth 3"#;
    let out=std::process::Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-Command",script]).output().map_err(|e|e.to_string())?;
    if !out.status.success(){return Err(String::from_utf8_lossy(&out.stderr).into_owned());}
    let rows:Value=serde_json::from_slice(&out.stdout).map_err(|e|e.to_string())?;
    let rows=rows.as_array().ok_or("Unexpected inventory response")?;
    let mut report=format!("Registry uninstall inventory: {} entries\nNot exhaustive; missing versions require manual verification.\n",rows.len());
    for r in rows { report.push_str(&format!("{} | {} | {}\n  {}\n",r["DisplayName"],r["DisplayVersion"],r["Publisher"],r["PSPath"])); }
    Ok(report)
}
fn valid_cve(s:&str)->bool {let p:Vec<_>=s.split('-').collect();p.len()==3&&p[0]=="CVE"&&p[1].len()==4&&p[2].len()>=4&&p[1].bytes().all(|b|b.is_ascii_digit())&&p[2].bytes().all(|b|b.is_ascii_digit())}
fn fetch(c:&reqwest::blocking::Client,url:&str,key:&str,value:&str)->Result<Value,String>{c.get(url).query(&[(key,value)]).send().and_then(|r|r.error_for_status()).and_then(|r|r.json()).map_err(|e|e.to_string())}
pub fn lookup(id:String)->Result<String,String>{
 let id=id.trim().to_ascii_uppercase();if !valid_cve(&id){return Err("Enter a valid CVE identifier".into());}
 let c=reqwest::blocking::Client::builder().timeout(Duration::from_secs(25)).user_agent("GRAVEMIND-DREADLOCK/4.6").build().map_err(|e|e.to_string())?;
 let n=fetch(&c,"https://services.nvd.nist.gov/rest/json/cves/2.0","cveId",&id)?;
 let v=n["vulnerabilities"].as_array().and_then(|a|a.first()).ok_or("No NVD record found")?;
 let r=&v["cve"];
 let mut s=format!("{} — advisory review, NOT verified endpoint exposure\nNVD status: {}\n",id,r["vulnStatus"]);
 if let Some(d)=r["descriptions"].as_array().and_then(|a|a.iter().find(|x|x["lang"]=="en")){s.push_str(d["value"].as_str().unwrap_or(""));}
 s.push_str(&format!("\nCVSS metrics: {}\nAffected configurations (review version bounds and logical conditions): {}\n",r["metrics"],r["configurations"]));
 s.push_str(&format!("CISA KEV date in NVD: {} (missing means unknown here)\n",r["cisaExploitAdd"]));
 match fetch(&c,"https://api.first.org/data/v1/epss","cve",&id){Ok(e)=>s.push_str(&format!("EPSS response: {}\n",e["data"])),Err(e)=>s.push_str(&format!("EPSS unavailable: {e}\n"))};
 s.push_str("Remediation: verify installed version against vendor advisory and apply vendor-supported updates.\nVendor/patch advisory references:\n");
 if let Some(a)=r["references"].as_array(){for x in a {if x["tags"].as_array().map(|t|t.iter().any(|y|y=="Vendor Advisory"||y=="Patch")).unwrap_or(false){s.push_str(&format!("{}\n",x["url"].as_str().unwrap_or("")));}}}
 Ok(s)
}
#[cfg(test)] mod tests {use super::*;#[test]fn cve_validation(){assert!(valid_cve("CVE-2025-12345"));assert!(!valid_cve("CVE-2025-abcde"));assert!(!valid_cve("CVE-25-1234"));}}
