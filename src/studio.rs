use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};

const PHOENIX_HASH: &str = "5936e95f13aa4112b1115afc9c2bd158b7d802681145f73d2f823dd202ce93b0";
pub const BASE: &str = include_str!("../ProximityCord.theme.css");
pub const OPTIONS: [(&str, &str, &str); 4] = [
    (
        "ReadingColumn",
        "Ограничить ширину текста",
        include_str!("../styles/ReadingColumn.css"),
    ),
    (
        "QuietMotion",
        "Сократить анимации в чате",
        include_str!("../styles/QuietMotion.css"),
    ),
    (
        "CodeWrap",
        "Переносить длинные строки кода",
        include_str!("../styles/CodeWrap.css"),
    ),
    (
        "FocusLinks",
        "Подчеркнуть ссылки в сообщениях",
        include_str!("../styles/FocusLinks.css"),
    ),
];

pub fn verify(path: &Path) -> io::Result<()> {
    let dir = if path.is_dir() {
        path
    } else {
        path.parent()
            .ok_or_else(|| io::Error::other("Укажите папку Phoenix"))?
    };
    let manifest: serde_json::Value =
        serde_json::from_reader(fs::File::open(dir.join("discord-packaging.json"))?.take(65536))?;
    if manifest["platform"] != "win"
        || manifest["channel"] != "stable"
        || manifest["runtime_executable"] != "Discord.exe"
    {
        return Err(io::Error::other("Ожидается Phoenix Stable для Windows"));
    }
    let mut file = fs::File::open(dir.join("Discord.exe"))?;
    let mut hash = Sha256::new();
    if file.metadata()?.len() != 534979000
        || io::copy(&mut file, &mut hash)? != 534979000
        || format!("{:x}", hash.finalize()) != PHOENIX_HASH
    {
        return Err(io::Error::other(
            "Discord.exe отличается от образца Phoenix 2.0.101652",
        ));
    }
    Ok(())
}

pub fn inspect(path: &Path) -> io::Result<serde_json::Value> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|n| n.to_ascii_lowercase().ends_with(".css"))
        .ok_or_else(|| io::Error::other("Выберите CSS-файл"))?;
    let mut text = String::new();
    fs::File::open(path)?
        .take(4_194_305)
        .read_to_string(&mut text)?;
    if text.len() > 4_194_304 {
        return Err(io::Error::other("Размер темы превышает 4 МиБ"));
    }
    Ok(crate::metadata(&text, name))
}

pub fn render(radius: u8, shade: u8, options: [bool; 4]) -> String {
    let mut css = BASE
        .replace("9px", &format!("{}px", radius.min(24)))
        .replace(
            "#101013",
            &format!("#{shade:02x}{shade:02x}{:02x}", shade.saturating_add(3)),
        );
    for ((name, _, style), enabled) in OPTIONS.iter().zip(options) {
        if enabled {
            css.push_str(&format!("\n/* {name} */\n{style}\n"));
        }
    }
    css
}
pub fn export(dir: &Path, css: &str) -> io::Result<()> {
    fs::File::create_new(dir.join("ProximityCord.theme.css"))?.write_all(css.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn default_matches_original() {
        assert_eq!(render(9, 16, [false; 4]), BASE);
    }
    #[test]
    fn presets_are_independent() {
        for i in 0..4 {
            let css = render(18, 0, std::array::from_fn(|j| i == j));
            assert!(css.contains("18px") && css.contains("#000003"));
            for (j, (_, _, rule)) in OPTIONS.iter().enumerate() {
                assert_eq!(css.contains(rule), i == j);
            }
        }
    }
    #[test]
    fn preserve_existing_file() {
        let dir = std::env::temp_dir().join(format!("pc-theme-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        export(&dir, BASE).unwrap();
        assert_eq!(
            export(&dir, "other").unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        let path = dir.join("ProximityCord.theme.css");
        assert_eq!(inspect(&path).unwrap()["author"], "ProximityDevProject");
        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
