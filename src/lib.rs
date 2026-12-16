// Adapted from Vencord src/main/themes/index.ts (Apache-2.0)
// Copyright 2023 BetterDiscord contributors and Vendicated and Vencord contributors.
// Rust implementation and WebAssembly interface by ProximityCord contributors.
use serde_json::{json, Value};

pub fn metadata(css: &str, file: &str) -> Value {
    let name = file
        .get(file.len().saturating_sub(4)..)
        .filter(|ext| ext.eq_ignore_ascii_case(".css"))
        .map_or(file, |_| &file[..file.len() - 4]);
    let mut result = json!({"fileName":file,"name":name,"author":"Unknown Author","description":"A Discord Theme."});
    let Some(block) = css.split("/**").nth(1) else {
        return result;
    };
    let mut field = "";
    let mut value = String::new();
    let mut save = |key: &str, text: &str| {
        if matches!(
            key,
            "name"
                | "author"
                | "description"
                | "version"
                | "source"
                | "website"
                | "invite"
                | "license"
        ) {
            result[key] = Value::String(text.trim().to_owned());
        }
    };
    for (i, line) in block.split("*/").next().unwrap().lines().enumerate() {
        let line = if i == 0 { line } else { line.trim_start() };
        let line = line
            .strip_prefix('*')
            .map_or(line, |s| s.strip_prefix(' ').unwrap_or(s));
        if line.is_empty() {
            continue;
        }
        if let Some(tag) = line.strip_prefix('@').filter(|s| !s.starts_with(' ')) {
            save(field, &value);
            let (key, text) = tag.split_once(' ').unwrap_or(("", ""));
            field = key;
            value = text.to_owned();
        } else {
            value.push(' ');
            value.push_str(
                &line
                    .strip_prefix(r"\@")
                    .map_or(line, |_| &line[1..])
                    .replacen(r"\n", "\n", 1),
            );
        }
    }
    save(field, &value);
    result
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    use std::cell::RefCell;
    // The host writes [filename bytes][CSS bytes] then reads JSON until the next call.
    thread_local! { static BUFFER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }
    #[no_mangle]
    pub extern "C" fn reserve(size: usize) -> *mut u8 {
        BUFFER.with_borrow_mut(|b| {
            b.resize(size, 0);
            b.as_mut_ptr()
        })
    }
    #[no_mangle]
    pub extern "C" fn parse(offset: usize) -> *const u8 {
        BUFFER.with_borrow_mut(|b| {
            let (file, css) = std::str::from_utf8(b).unwrap().split_at(offset);
            *b = serde_json::to_vec(&super::metadata(css, file)).unwrap();
            b.as_ptr()
        })
    }
    #[no_mangle]
    pub extern "C" fn length() -> usize {
        BUFFER.with_borrow(Vec::len)
    }
}

#[test]
fn fallback() {
    assert_eq!(metadata("", "ночь.theme.CSS")["name"], "ночь.theme");
}
#[test]
fn multiline() {
    let info = metadata(
        "\u{feff}/**\r\n * @name Луна\r\n * @description Dark\n * \\@night\n */",
        "a.css",
    );
    assert_eq!(info["name"], "Луна");
    assert_eq!(info["description"], "Dark @night");
}

#[cfg(not(target_arch = "wasm32"))]
pub mod studio;
