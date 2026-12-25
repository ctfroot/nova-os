//! os-release dosyasını okuma ve NOVA OS kimliğini üretme.

/// Bu satır, dosyanın NOVA tarafından yazıldığını belirtir.
pub const MARKER: &str = "# novactl tarafından üretildi";

const OVERRIDES: [(&str, &str); 4] = [
    ("NAME", "\"NOVA OS\""),
    ("PRETTY_NAME", "\"NOVA OS\""),
    ("ID", "nova"),
    ("ID_LIKE", "\"archarm arch\""),
];

pub fn value(content: &str, key: &str) -> Option<String> {
    content.lines().find_map(|line| {
        let (k, v) = line.split_once('=')?;
        (k == key).then(|| v.trim_matches(|c| c == '"' || c == '\'').to_string())
    })
}

/// Temel dağıtımın alanlarını korur, yalnızca kimlik alanlarını değiştirir.
pub fn brand(base: &str) -> String {
    let mut out = format!("{MARKER}\n");
    for (key, val) in OVERRIDES {
        out.push_str(&format!("{key}={val}\n"));
    }
    for line in base.lines() {
        let overridden = line
            .split_once('=')
            .is_some_and(|(k, _)| OVERRIDES.iter().any(|(o, _)| *o == k));
        if !overridden && !line.starts_with('#') {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "NAME=\"Arch Linux ARM\"\nID=archarm\nID_LIKE=arch\nHOME_URL=\"https://archlinuxarm.org/\"\n";

    #[test]
    fn replaces_identity_and_keeps_other_fields() {
        let out = brand(BASE);
        assert_eq!(value(&out, "NAME").as_deref(), Some("NOVA OS"));
        assert_eq!(value(&out, "ID").as_deref(), Some("nova"));
        assert_eq!(
            value(&out, "HOME_URL").as_deref(),
            Some("https://archlinuxarm.org/")
        );
        assert_eq!(out.matches("\nID=").count(), 1);
        assert!(!out.contains("Arch Linux ARM\""));
    }
}
