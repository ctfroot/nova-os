use std::io;
use std::path::Path;

use crate::{identity, sysinfo, welcome};

const USAGE: &str = "Kullanım: novactl [--root DİZİN] <komut>

Komutlar:
  info              Sistem bilgilerini göster
  welcome           Karşılama ekranını göster
  identity apply    NOVA OS kimliğini uygula (root)
  identity revert   Önceki kimliğe dön (root)
  identity status   Etkin kimliği göster";

pub fn run(args: &[String]) -> io::Result<()> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let (root, command) = match args.as_slice() {
        ["--root", dir, rest @ ..] => (Path::new(*dir), rest),
        rest => (Path::new("/"), rest),
    };

    match command {
        ["info"] => print!("{}", sysinfo::SystemInfo::read(root)),
        ["welcome"] => print!("{}", welcome::render(&sysinfo::SystemInfo::read(root))),
        ["identity", "apply"] => identity::apply(root)?,
        ["identity", "revert"] => identity::revert(root)?,
        ["identity", "status"] => println!("{}", sysinfo::SystemInfo::read(root).os),
        [] | ["help" | "--help" | "-h"] => println!("{USAGE}"),
        ["--version"] => println!("novactl {}", env!("CARGO_PKG_VERSION")),
        _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE)),
    }
    Ok(())
}
