// SPDX-License-Identifier: GPL-2.0-or-later

//! The player's own font, which all games use before theirs.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use nscript_host::{language, translate};
use nscript_text::Font;
use serde::Serialize;

use crate::library::write_whole;

/// No font for reading is as large, but a wrong file could be.
const MAX_BYTES: u64 = 200 << 20;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Info {
    pub name: String,
}

/// A folder that cannot be the one of a game, because their names have no dot at the start.
fn folder(data: &Path) -> PathBuf {
    data.join(".font")
}

/// The chosen font, if it can be read.
pub fn chosen(data: &Path) -> Option<(Font, Info)> {
    let folder = folder(data);
    let font = Font::new(fs::read(folder.join("font")).ok()?)?;
    let file_name = fs::read_to_string(folder.join("name")).unwrap_or_default();
    let info = describe(&font, &file_name);
    Some((font, info))
}

fn describe(font: &Font, file_name: &str) -> Info {
    let stem = file_name
        .rsplit_once('.')
        .map_or(file_name, |(stem, _)| stem);
    let name = font.name(&[language()]).unwrap_or_else(|| stem.to_owned());
    Info { name }
}

/// Copies a font to where all games find it. The old one stays if this fails.
pub fn choose(data: &Path, path: &Path, file_name: &str) -> Result<Info, String> {
    let is_too_large = fs::metadata(path).map_err(|e| e.to_string())?.len() > MAX_BYTES;
    let bytes = match is_too_large {
        true => Vec::new(),
        false => fs::read(path).map_err(|e| e.to_string())?,
    };
    let font = Font::new(bytes.clone());
    // A font of icons, or one that is damaged, would hide nothing but also show nothing.
    let font = font.filter(|font| ['A', 'あ', '一'].iter().any(|&c| font.has(c)));
    let font = font.ok_or_else(|| {
        translate("This file is not a font that games can use. Choose a TTF, OTF or TTC file.")
    })?;
    let folder = folder(data);
    let write = |name, data: &[u8]| write_whole(&folder.join(name), data);
    write("font", &bytes)
        .and_then(|()| write("name", file_name.as_bytes()))
        .map_err(|e| e.to_string())?;
    Ok(describe(&font, file_name))
}

/// Goes back to the fonts of the games and the app.
pub fn remove(data: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder(data)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}
