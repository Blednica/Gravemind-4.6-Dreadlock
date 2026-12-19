use std::{net::{IpAddr,SocketAddr,TcpStream},time::Duration};
pub fn scan(target:String, ports:String)->Result<String,String>{
 let ip:IpAddr=target.trim().parse().map_err(|_|"Enter one literal IP address".to_string())?;
 let mut list=Vec::new();
 for part in ports.split(','){let p:u16=part.trim().parse().map_err(|_|"Enter comma-separated ports (1–65535)".to_string())?;if p==0{return Err("Port zero is invalid".into())} if !list.contains(&p){list.push(p);}}
 if list.is_empty()||list.len()>128{return Err("Select 1–128 ports".into())}
 let mut out=format!("TCP connect assessment: {ip}\nPORT\tSTATE\n");
 for p in list {let state=match TcpStream::connect_timeout(&SocketAddr::new(ip,p),Duration::from_millis(500)){Ok(_)=>"OPEN",Err(ref e) if e.kind()==std::io::ErrorKind::ConnectionRefused=>"REFUSED",Err(_)=>"UNREACHABLE / TIMEOUT"};out.push_str(&format!("{p}\t{state}\n"));}Ok(out)
}
