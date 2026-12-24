//! Text of the search field. The caret is always at its end.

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

    pub fn length_utf16(&self) -> usize {
        to_utf16(&self.text, self.text.len())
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

    pub fn delete_last(&mut self) {
        self.marked = None;
        self.text.pop();
    }

    /// Without a range, the composed part is replaced, or the text is added at the end.
    pub fn insert(&mut self, range: Option<Range<usize>>, new_text: &str, typing: Typing) {
        let end = self.text.len();
        let replaced = range.map(|range| to_bytes(&self.text, &range)).or(self.marked.take());
        let replaced = replaced.unwrap_or(end..end);
        let kept = self.text.chars().count() - self.text[replaced.clone()].chars().count();
        let room = MAX_CHARACTERS.saturating_sub(kept);
        let accepted: String =
            new_text.chars().filter(|character| !character.is_control()).take(room).collect();
        self.text.replace_range(replaced.clone(), &accepted);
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
