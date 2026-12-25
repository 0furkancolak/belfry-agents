//! Text, caret and selection of the search field.

#[cfg(test)]
mod tests;

use std::ops::Range;

const MAX_CHARACTERS: usize = 100;

/// Positions from outside are in UTF-16 units, as input methods count them.
#[derive(Debug, Default)]
pub struct SearchText {
    text: String,
    /// The part an input method is still composing, in bytes.
    marked: Option<Range<usize>>,
    /// Where the selection began, in bytes. Without a selection it is where the caret is.
    anchor: usize,
    caret: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motion {
    Left,
    Right,
    Start,
    End,
}

/// What happens to the selection when the caret moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selecting {
    Extend,
    Drop,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Typing {
    Finished,
    Composing,
}

impl SearchText {
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Of a position in bytes.
    pub fn utf16_at(&self, position: usize) -> usize {
        to_utf16(&self.text, position.min(self.text.len()))
    }

    pub fn marked_utf16(&self) -> Option<Range<usize>> {
        let marked = self.marked.as_ref()?;
        Some(to_utf16(&self.text, marked.start)..to_utf16(&self.text, marked.end))
    }

    pub fn slice_utf16(&self, range: &Range<usize>) -> &str {
        &self.text[to_bytes(&self.text, range)]
    }

    pub fn finish_composing(&mut self) {
        self.marked = None;
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// In bytes.
    pub fn caret(&self) -> usize {
        self.caret
    }

    /// In bytes, empty without a selection.
    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }

    pub fn selected_text(&self) -> &str {
        &self.text[self.selection()]
    }

    pub fn selection_utf16(&self) -> Range<usize> {
        let selection = self.selection();
        to_utf16(&self.text, selection.start)..to_utf16(&self.text, selection.end)
    }

    pub fn is_caret_at_selection_start(&self) -> bool {
        self.caret < self.anchor
    }

    pub fn select_all(&mut self) {
        (self.anchor, self.caret) = (0, self.text.len());
    }

    pub fn move_caret(&mut self, motion: Motion, selecting: Selecting) {
        let selection = self.selection();
        let leaves_selection = selecting == Selecting::Drop && !selection.is_empty();
        let target = match motion {
            Motion::Left if leaves_selection => selection.start,
            Motion::Right if leaves_selection => selection.end,
            Motion::Left => self.before(self.caret),
            Motion::Right => self.after(self.caret),
            Motion::Start => 0,
            Motion::End => self.text.len(),
        };
        self.place_caret(target, selecting);
    }

    /// The position in bytes must come from this text.
    pub fn place_caret(&mut self, position: usize, selecting: Selecting) {
        self.marked = None;
        self.caret = position.min(self.text.len());
        if selecting == Selecting::Drop {
            self.anchor = self.caret;
        }
    }

    /// Deletes the selection, or the character next to the caret in this direction.
    pub fn delete(&mut self, motion: Motion) {
        self.marked = None;
        if self.selection().is_empty() {
            self.move_caret(motion, Selecting::Extend);
        }
        self.insert(None, "", Typing::Finished);
    }

    fn before(&self, position: usize) -> usize {
        self.text[..position].char_indices().next_back().map_or(0, |(start, _)| start)
    }

    fn after(&self, position: usize) -> usize {
        position + self.text[position..].chars().next().map_or(0, char::len_utf8)
    }

    /// Without a range, the composed part or the selection is replaced.
    pub fn insert(&mut self, range: Option<Range<usize>>, new_text: &str, typing: Typing) {
        let replaced = range.map(|range| to_bytes(&self.text, &range)).or(self.marked.take());
        let replaced = replaced.unwrap_or(self.selection());
        let kept = self.text.chars().count() - self.text[replaced.clone()].chars().count();
        let room = MAX_CHARACTERS.saturating_sub(kept);
        let accepted: String =
            new_text.chars().filter(|character| !character.is_control()).take(room).collect();
        self.text.replace_range(replaced.clone(), &accepted);
        self.caret = replaced.start + accepted.len();
        self.anchor = self.caret;
        let is_composing = typing == Typing::Composing && !accepted.is_empty();
        self.marked = is_composing.then(|| replaced.start..replaced.start + accepted.len());
    }
}

fn to_utf16(text: &str, bytes: usize) -> usize {
    text[..bytes].encode_utf16().count()
}

/// Positions inside a character or behind the end move to the next possible place.
fn to_bytes(text: &str, range: &Range<usize>) -> Range<usize> {
    let position = |utf16: usize| {
        let mut passed = 0;
        for (byte, character) in text.char_indices() {
            if passed >= utf16 {
                return byte;
            }
            passed += character.len_utf16();
        }
        text.len()
    };
    let start = position(range.start);
    start..position(range.end).max(start)
}
