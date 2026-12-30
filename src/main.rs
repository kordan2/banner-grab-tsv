use std::{env, fs, io::Read, net::TcpStream};
fn main() {
    let addr = env::var("BANNER_HOST").unwrap_or_else(|_| "127.0.0.1:22".into());
    let mut buf = [0u8; 64];
    let n = TcpStream::connect(&addr).ok().and_then(|mut s| s.read(&mut buf).ok()).unwrap_or(0);
    let line = format!("{}\t{}\n", addr, String::from_utf8_lossy(&buf[..n]).trim());
    let tmp = env::var("BANNER_TMP").unwrap_or_else(|_| "/tmp/banner.tsv.tmp".into());
    let _ = fs::write(&tmp, &line).and_then(|_| fs::rename(&tmp, "/tmp/banner.tsv"));
    print!("{}", line);
}
#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
