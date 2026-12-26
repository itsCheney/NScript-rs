// SPDX-License-Identifier: GPL-2.0-or-later

//! `input`, `inputstr` and `inputnum`: a question that the player answers by typing.
//!
//! The engine draws the question and the text by itself, as a page of the menu. The application
//! either passes on what is typed, with [`Engine::type_text`], [`Engine::show_composition`] and
//! [`Engine::edit`], or shows [`Engine::question`] in a dialog of its own and gives the whole
//! text to [`Engine::answer`].

use nscript_render::{Rect, Sprite, Surface};
use nscript_script::VarRef;
use nscript_vm::Result;

use crate::{Engine, args::Args, game::codec, menu::Page, text::still};

/// Most cells of a text if the script sets no limit.
const MAX_CELLS: usize = 1000;
/// Cells of the field if the script sets no limit, and the fewest that it has.
const USUAL_CELLS: usize = 40;
const FEWEST_CELLS: usize = 8;
const FIELD: u32 = 0xff20_2020;
const EDGE: u32 = 0xffff_ffff;
/// Darkens what is behind the question, as some games have a window that is hardly dark.
const SHADE: u32 = 0xd800_0000;

/// What the game asks the player to type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// Another one for each question.
    pub number: u32,
    pub text: String,
    /// What is in the field.
    pub value: String,
    /// The longest answer. An ASCII character counts as 1 and most others as 2.
    pub max_length: usize,
    /// ASCII characters become full-width ones, which count as 2.
    pub is_wide: bool,
    /// Only a whole number is an answer.
    pub is_number: bool,
}

/// A key that changes the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edit {
    /// Deletes the character before the caret.
    Backspace,
    /// Deletes the one after it.
    Delete,
    Left,
    Right,
    Home,
    End,
}

/// The text that the player is typing.
pub(crate) struct Typing {
    target: Option<VarRef>,
    question: Vec<u8>,
    /// What the variable gets if the player changes nothing. Without it the variable stays.
    default: Option<Vec<u8>>,
    /// The default as it was shown.
    first: String,
    text: String,
    /// Place of the caret in `text`, in bytes.
    caret: usize,
    /// What an input method has not finished yet. It is shown at the caret.
    composition: String,
    max_length: usize,
    is_wide: bool,
    is_number: bool,
    /// Where the caret is on the screen.
    caret_area: Rect,
}

/// How much of the longest answer a character takes, which is its bytes in Shift-JIS and GBK.
fn cells(c: char) -> usize {
    match c {
        '\0'..='\x7f' | '\u{ff61}'..='\u{ff9f}' => 1,
        _ => 2,
    }
}

fn length(text: &str) -> usize {
    text.chars().map(cells).sum()
}

fn full_width(c: char) -> char {
    match c {
        ' ' => '\u{3000}',
        '!'..='~' => char::from_u32(c as u32 + 0xfee0).unwrap_or(c),
        _ => c,
    }
}

/// Input methods for Japanese and Chinese often give digits like these.
fn half_width(c: char) -> char {
    match c {
        '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0).unwrap_or(c),
        '\u{2212}' => '-',
        _ => c,
    }
}

impl Typing {
    /// Puts in as much of a text as there is room for, without what the game cannot store.
    fn insert(&mut self, text: &str, encoding: &'static encoding_rs::Encoding) {
        let mut room = self.max_length.saturating_sub(length(&self.text));
        for c in text.chars() {
            let c = match (self.is_number, self.is_wide) {
                (true, _) => half_width(c),
                (_, true) => full_width(c),
                _ => c,
            };
            let is_wanted = match self.is_number {
                true => c.is_ascii_digit() || (c == '-' && self.caret == 0),
                false => !c.is_control(),
            };
            if !is_wanted || encoding.encode(c.encode_utf8(&mut [0; 4])).2 {
                continue;
            }
            let Some(rest) = room.checked_sub(cells(c)) else {
                return;
            };
            room = rest;
            self.text.insert(self.caret, c);
            self.caret += c.len_utf8();
        }
    }

    fn edit(&mut self, edit: Edit) {
        let (before, after) = self.text.split_at(self.caret);
        let previous = before.chars().next_back().map_or(0, char::len_utf8);
        let next = after.chars().next().map_or(0, char::len_utf8);
        match edit {
            Edit::Backspace if previous > 0 => {
                self.caret -= previous;
                self.text.remove(self.caret);
            }
            Edit::Delete if next > 0 => _ = self.text.remove(self.caret),
            Edit::Backspace | Edit::Delete => {}
            Edit::Left => self.caret -= previous,
            Edit::Right => self.caret += next,
            Edit::Home => self.caret = 0,
            Edit::End => self.caret = self.text.len(),
        }
    }
}

impl Engine {
    /// Carries out a command that asks for text. Returns whether it is one.
    pub(crate) fn typing_command(&mut self, name: &str, a: Args<'_>) -> Result<bool> {
        let (default, limit) = match name {
            "input" => (Some(a.bytes(2).to_vec()), 3),
            "inputstr" => (None, 2),
            "inputnum" => (None, a.len()),
            _ => return Ok(false),
        };
        let max_length = match usize::try_from(a.int(limit)) {
            Ok(max @ 1..) => max.min(MAX_CELLS),
            _ => MAX_CELLS,
        };
        let shown = default.as_deref().unwrap_or_default();
        // The marker of half-width text is not part of it.
        let first = self.decode(shown.strip_prefix(b"`").unwrap_or(shown));
        self.extras.typed += 1;
        self.extras.typing = Some(Typing {
            target: a.target(0).cloned(),
            question: a.bytes(1).to_vec(),
            default,
            text: first.clone(),
            caret: first.len(),
            first,
            composition: String::new(),
            max_length,
            is_wide: a.int(limit + 1) != 0,
            is_number: name == "inputnum",
            caret_area: Rect::new(0, 0, 0, 0),
        });
        // The first click or key would only end these.
        self.stop_automatic();
        self.skipping = false;
        self.open_menu(Page::Type);
        Ok(true)
    }

    /// What the player should type now.
    pub fn question(&self) -> Option<Question> {
        let typing = self.extras.typing.as_ref()?;
        let text = &typing.question;
        Some(Question {
            number: self.extras.typed,
            text: self.decode(text.strip_prefix(b"`").unwrap_or(text)),
            value: typing.text.clone(),
            max_length: typing.max_length,
            is_wide: typing.is_wide,
            is_number: typing.is_number,
        })
    }

    /// Answers the question with this number. What does not fit in is cut off.
    pub fn answer(&mut self, number: u32, text: &str) {
        if number != self.extras.typed {
            return;
        }
        let encoding = codec(self.vm.dialect().encoding);
        let Some(typing) = &mut self.extras.typing else {
            return;
        };
        if typing.text != text {
            typing.text.clear();
            typing.caret = 0;
            typing.insert(text, encoding);
        }
        self.end_typing(true);
    }

    /// Puts text at the caret.
    pub fn type_text(&mut self, text: &str) {
        let encoding = codec(self.vm.dialect().encoding);
        if let Some(typing) = &mut self.extras.typing {
            typing.composition.clear();
            typing.insert(text, encoding);
            self.open_menu(Page::Type);
        }
    }

    /// Shows what an input method has not finished yet.
    pub fn show_composition(&mut self, text: &str) {
        if let Some(typing) = &mut self.extras.typing
            && typing.composition != text
        {
            typing.composition = text.into();
            self.open_menu(Page::Type);
        }
    }

    pub fn edit(&mut self, edit: Edit) {
        if let Some(typing) = &mut self.extras.typing {
            typing.edit(edit);
            self.open_menu(Page::Type);
        }
    }

    /// Where the caret is on the screen, for the window of an input method.
    pub fn caret(&self) -> Option<Rect> {
        self.extras.typing.as_ref().map(|typing| typing.caret_area)
    }

    /// Goes on with the game. Without `accepts` it is as if nothing had been typed.
    pub(crate) fn end_typing(&mut self, accepts: bool) {
        let Some(typing) = self.extras.typing.take() else {
            return;
        };
        self.close_menu();
        let target = typing.target.as_ref();
        let is_new = accepts && (typing.text != typing.first || typing.default.is_none());
        let stored = match (is_new, typing.default) {
            (true, _) if typing.is_number => {
                // A number that is too large goes to the end of the range.
                let value = typing.text.parse::<i128>().unwrap_or(0);
                let value = value.clamp(i32::MIN.into(), i32::MAX.into());
                self.store(target, value as i32)
            }
            (true, _) => {
                let codec = codec(self.vm.dialect().encoding);
                let text = codec.encode(&typing.text).0.into_owned();
                self.store_str(target, text)
            }
            (false, Some(default)) => self.store_str(target, default),
            (false, None) => Ok(()),
        };
        self.failure = stored.err();
    }

    fn typed_width(&mut self, text: &str) -> i32 {
        match text {
            "" => 0,
            text => self.menu_width(&self.encode(text)),
        }
    }

    /// Draws the question, the field with the text, and a button.
    pub(crate) fn draw_typing(&mut self) {
        let Some(typing) = &self.extras.typing else {
            return;
        };
        let question = typing.question.clone();
        let (before, after) = typing.text.split_at(typing.caret);
        let (before, after) = (before.to_owned(), after.to_owned());
        let composition = typing.composition.clone();
        let wanted = match typing.max_length {
            MAX_CELLS => USUAL_CELLS,
            max => max.max(FEWEST_CELLS),
        };

        let pitch = self.menu_pitch();
        let screen = self.screen.rect();
        let y = (screen.h - 5 * pitch[1]) / 2;
        let question_height = self.add_label(&question, y).max(pitch[1]);

        let padding = (pitch[0] / 4).max(2);
        let widest = screen.w * 9 / 10 - 2 * padding;
        let room = (wanted as i32).saturating_mul(pitch[0]) / 2 + 2;
        let room = room.min(widest).max(pitch[0]);
        let field = Rect::new(
            (screen.w - room) / 2 - padding,
            y + question_height + pitch[1] / 2,
            room + 2 * padding,
            pitch[1] + 2 * padding,
        );
        let mut picture = Surface::new(field.w as u32, field.h as u32, EDGE);
        picture.fill(Rect::new(1, 1, field.w - 2, field.h - 2), FIELD);

        // The end of a long text before the caret is what matters.
        let mut head = &*before;
        let tail = self.typed_width(&composition);
        while !head.is_empty() && self.typed_width(head) + tail > room - 2 {
            let mut chars = head.chars();
            chars.next();
            head = chars.as_str();
        }
        let start = self.typed_width(head);
        let caret = start + tail;
        let mut rest = &*after;
        while !rest.is_empty() && caret + self.typed_width(rest) > room {
            let mut chars = rest.chars();
            chars.next_back();
            rest = chars.as_str();
        }
        if tail > 0 {
            let line = Rect::new(padding + start, field.h - padding, tail, 1);
            picture.fill(line, EDGE);
        }
        let bar = Rect::new(padding + caret, padding, 2, pitch[1]);
        picture.fill(bar, EDGE);
        self.add_picture(picture, field.x, field.y);
        let line = format!("{head}{composition}{rest}");
        if !line.is_empty() {
            let line = self.encode(&line);
            let image = self.draw_line(&line);
            self.add_picture(image, field.x + padding, field.y + padding);
        }
        if let Some(typing) = &mut self.extras.typing {
            typing.caret_area = Rect::new(field.x + bar.x, field.y + bar.y, bar.w, bar.h);
        }

        let answer = self.encode(self.accept_word());
        let x = (screen.w - self.menu_width(&answer)) / 2;
        let y = field.y + field.h + pitch[1] / 2;
        self.add_line(1, &answer, x, y, false);

        // The pictures so far are the question and the field.
        let bottom = y + pitch[1] + pitch[1] / 2;
        if let Some(menu) = &mut self.menu {
            let edges = menu.labels.iter().map(|label| {
                let left = label.x.min(screen.w - label.x - label.width() as i32);
                (left, label.y)
            });
            let (left, top) = edges.fold((x, y), |a, b| (a.0.min(b.0), a.1.min(b.1)));
            let area = Rect::new(left, top, screen.w - 2 * left, bottom - top);
            let area = Rect::new(
                area.x - pitch[0],
                area.y - pitch[1] / 2,
                area.w + 2 * pitch[0],
                area.h + pitch[1] / 2,
            );
            if let Some(area) = area.intersect(screen) {
                let shade = Surface::new(area.w as u32, area.h as u32, SHADE);
                let mut shade = Sprite::from_premultiplied(shade, still(1), self.now);
                (shade.x, shade.y) = (area.x, area.y);
                menu.labels.insert(0, shade);
            }
        }
    }

    /// Adds a picture to the page of the menu.
    fn add_picture(&mut self, image: Surface, x: i32, y: i32) {
        let mut sprite = Sprite::from_premultiplied(image, still(1), self.now);
        (sprite.x, sprite.y) = (x, y);
        if let Some(menu) = &mut self.menu {
            menu.labels.push(sprite);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typing(max_length: usize) -> Typing {
        Typing {
            target: None,
            question: Vec::new(),
            default: None,
            first: String::new(),
            text: String::new(),
            caret: 0,
            composition: String::new(),
            max_length,
            is_wide: false,
            is_number: false,
            caret_area: Rect::new(0, 0, 0, 0),
        }
    }

    #[test]
    fn only_what_fits_and_can_be_stored() {
        let mut typing = typing(6);
        typing.insert("a\n月😀b姫c", encoding_rs::SHIFT_JIS);
        assert_eq!(typing.text, "a月b姫");
        typing.edit(Edit::Left);
        typing.edit(Edit::Backspace);
        typing.insert("d", encoding_rs::SHIFT_JIS);
        assert_eq!((&*typing.text, typing.caret), ("a月d姫", 5));
        typing.edit(Edit::Home);
        typing.edit(Edit::Backspace);
        typing.edit(Edit::Delete);
        assert_eq!(typing.text, "月d姫");
    }

    #[test]
    fn full_width_text_and_numbers() {
        let mut wide = typing(6);
        wide.is_wide = true;
        wide.insert("A 1~", encoding_rs::GBK);
        assert_eq!(wide.text, "Ａ　１");
        let mut number = typing(MAX_CELLS);
        number.is_number = true;
        number.insert("－１2-a３", encoding_rs::GBK);
        assert_eq!(number.text, "-123");
    }
}
