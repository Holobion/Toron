use super::folded_text::{find_folded, FoldedText};

/// How many characters are kept on each side of the found text.
const CONTEXT_LENGTH: usize = 50;

/// The part of a text where a searched term was found.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Excerpt {
    pub before: String,
    pub found: String,
    pub after: String,
}

impl Excerpt {
    /// Returns the surroundings of the first `term` of `text`, with `…` where the text is cut, or
    /// `None` when `text` does not contain it.
    pub fn around(text: &str, term: &FoldedText) -> Option<Self> {
        let range = find_folded(text, term)?;
        let (before, after) = (&text[..range.start], &text[range.end..]);
        let before_start = before
            .char_indices()
            .rev()
            .nth(CONTEXT_LENGTH)
            .map(|(index, character)| index + character.len_utf8());
        let after_end = after
            .char_indices()
            .nth(CONTEXT_LENGTH)
            .map(|(index, _)| index);
        Some(Self {
            before: before_start.map_or_else(
                || before.to_owned(),
                |start| format!("…{}", &before[start..]),
            ),
            found: text[range].to_owned(),
            after: after_end.map_or_else(|| after.to_owned(), |end| format!("{}…", &after[..end])),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn around(text: &str, term: &str) -> Option<Excerpt> {
        Excerpt::around(text, &FoldedText::of(term))
    }

    #[test]
    fn keeps_a_short_text_whole() {
        let excerpt = around("Demander à Zoé le devis", "zoe").expect("excerpt");
        assert_eq!(
            (
                excerpt.before.as_str(),
                excerpt.found.as_str(),
                excerpt.after.as_str()
            ),
            ("Demander à ", "Zoé", " le devis")
        );
        assert_eq!(around("Demander", "zoe"), None);
    }

    #[test]
    fn cuts_a_long_text_on_both_sides() {
        let long = "é".repeat(CONTEXT_LENGTH + 1);
        let excerpt = around(&format!("{long}devis{long}"), "devis").expect("excerpt");
        let kept = "é".repeat(CONTEXT_LENGTH);
        assert_eq!(excerpt.before, format!("…{kept}"));
        assert_eq!(excerpt.after, format!("{kept}…"));
    }
}
