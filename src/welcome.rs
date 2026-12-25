use crate::sysinfo::SystemInfo;

const LOGO: &str = r"
  _  _  _____   ___      ___  ___
 | \| |/ _ \ \ / /_\    / _ \/ __|
 | .` | (_) \ V / _ \  | (_) \__ \
 |_|\_|\___/ \_/_/ \_\  \___/|___/
";

pub fn render(info: &SystemInfo) -> String {
    format!("{LOGO}\n{info}\nPaket yönetimi için pacman kullanılır.\n")
}
