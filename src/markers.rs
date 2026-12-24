use std::collections::BTreeMap;

use kawi_plugin_sdk::types::DecorationStyle;

mod kind;

pub use kind::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Marker {
    pub line: u32,
    pub badge_start: u32,
    pub badge_end: u32,
    pub colon_start: u32,
    pub colon_end: u32,
    pub text_start: u32,
    pub text_end: u32,
    pub kind: Kind,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Counts {
    by_kind: [usize; Kind::ALL.len()],
}

impl Counts {
    pub fn from_markers(markers: &[Marker]) -> Self {
        let mut counts = Self::default();
        for marker in markers {
            counts.add(marker.kind);
        }
        counts
    }

    pub fn total(&self) -> usize {
        self.by_kind.iter().sum()
    }

    pub fn style(&self) -> DecorationStyle {
        Kind::ALL
            .into_iter()
            .filter(|kind| self.count(*kind) > 0)
            .max()
            .map(Kind::style)
            .unwrap_or(DecorationStyle::Muted)
    }

    pub fn status_text(&self) -> String {
        format!("markers {}", self.total())
    }

    pub fn message(&self) -> String {
        if self.total() == 0 {
            return "no markers".to_string();
        }
        let details = self.details();
        format!("{} markers: {details}", self.total())
    }

    fn count(&self, kind: Kind) -> usize {
        self.by_kind[kind as usize]
    }

    fn add(&mut self, kind: Kind) {
        self.by_kind[kind as usize] += 1;
    }

    fn details(&self) -> String {
        Kind::ALL
            .into_iter()
            .filter(|kind| self.count(*kind) > 0)
            .map(|kind| format!("{} {}", kind.label(), self.count(kind)))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

#[cfg(test)]
pub fn scan(text: &str) -> Vec<Marker> {
    let mut markers = Vec::new();
    for (line_index, line) in text.split('\n').enumerate() {
        let Ok(line_number) = u32::try_from(line_index) else {
            break;
        };
        scan_line(line_number, line, &mut markers);
    }
    sort_markers(&mut markers);
    markers
}

pub fn scan_line(line: u32, text: &str, markers: &mut Vec<Marker>) {
    for kind in Kind::ALL {
        collect_line(line, text, kind, markers);
    }
}

pub fn sort_markers(markers: &mut [Marker]) {
    markers.sort_by_key(|marker| (marker.line, marker.badge_start));
}

pub fn sign_lines(markers: &[Marker]) -> Vec<(u32, Kind)> {
    let mut lines = BTreeMap::new();
    for marker in markers {
        lines
            .entry(marker.line)
            .and_modify(|kind: &mut Kind| {
                if marker.kind > *kind {
                    *kind = marker.kind;
                }
            })
            .or_insert(marker.kind);
    }
    lines.into_iter().collect()
}

fn collect_line(line: u32, text: &str, kind: Kind, markers: &mut Vec<Marker>) {
    for keyword in kind.keywords() {
        for (start, matched) in text.match_indices(*keyword) {
            let end = start + matched.len();
            if !has_word_boundaries(text, start, end) {
                continue;
            }
            if let Some(marker) = marker(line, text, kind, start, end) {
                markers.push(marker);
            }
        }
    }
}

fn marker(line: u32, text: &str, kind: Kind, start: usize, end: usize) -> Option<Marker> {
    let colon_end = colon_end(text, end);
    let (badge_start, badge_end, colon_start, colon_end) = match colon_end {
        Some(colon_end) => (
            badge_start(text, start),
            colon_end,
            colon_end - 1,
            colon_end,
        ),
        None => (start, end, end, end),
    };
    let text_start = skip_whitespace(text, badge_end);
    let text_end = text.trim_end().len();
    Some(Marker {
        line,
        badge_start: u32::try_from(badge_start).ok()?,
        badge_end: u32::try_from(badge_end).ok()?,
        colon_start: u32::try_from(colon_start).ok()?,
        colon_end: u32::try_from(colon_end).ok()?,
        text_start: u32::try_from(text_start).ok()?,
        text_end: u32::try_from(text_end).ok()?,
        kind,
    })
}

fn colon_end(text: &str, end: usize) -> Option<usize> {
    let after = &text[end..];
    let colon = after.find(':')?;
    after[..colon]
        .chars()
        .all(char::is_whitespace)
        .then_some(end + colon + 1)
}

fn badge_start(text: &str, start: usize) -> usize {
    let leading = preceding_padding(text, start);
    start - leading
}

fn preceding_padding(text: &str, start: usize) -> usize {
    text[..start]
        .chars()
        .next_back()
        .filter(|character| character.is_whitespace())
        .map(char::len_utf8)
        .unwrap_or(0)
}

fn skip_whitespace(text: &str, start: usize) -> usize {
    text[start..]
        .char_indices()
        .find(|(_, character)| !character.is_whitespace())
        .map(|(offset, _)| start + offset)
        .unwrap_or(text.len())
}

fn has_word_boundaries(text: &str, start: usize, end: usize) -> bool {
    let before = text[..start].chars().next_back();
    let after = text[end..].chars().next();
    !before.is_some_and(is_word_character) && !after.is_some_and(is_word_character)
}

fn is_word_character(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

#[cfg(test)]
mod alias_tests;
#[cfg(test)]
mod tests;
