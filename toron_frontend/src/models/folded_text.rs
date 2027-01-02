use unicode_normalization::{char::decompose_compatible, char::is_combining_mark};

/// A text without its case, accents and ligatures, to compare what the user types with what is
/// stored: `Œuvre à l’Été` becomes `oeuvre a l'ete`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FoldedText(String);

impl FoldedText {
    /// Folds `text`.
    pub fn of(text: &str) -> Self {
        let mut folded = String::with_capacity(text.len());
        for character in text.chars() {
            fold_char(character, &mut |piece| folded.push(piece));
        }
        Self(folded)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns whether `other` is somewhere in this text.
    pub fn contains(&self, other: &Self) -> bool {
        self.0.contains(&other.0)
    }
}

/// Returns the first part of `text` that reads like `searched` once folded, as a range of bytes
/// of `text`, or `None` when there is none.
pub fn find_folded(text: &str, searched: &FoldedText) -> Option<std::ops::Range<usize>> {
    let mut folded = String::with_capacity(text.len());
    let mut origins = Vec::with_capacity(text.len());
    for (start, character) in text.char_indices() {
        let end = start + character.len_utf8();
        fold_char(character, &mut |piece| {
            folded.push(piece);
            origins.resize(folded.len(), start..end);
        });
    }
    let first = folded.find(searched.as_str())?;
    let last = (first + searched.as_str().len()).checked_sub(1)?;
    Some(origins.get(first)?.start..origins.get(last)?.end)
}

fn fold_char(character: char, push: &mut impl FnMut(char)) {
    for lowercase in character.to_lowercase() {
        decompose_compatible(lowercase, |piece| match piece {
            'œ' => "oe".chars().for_each(&mut *push),
            'æ' => "ae".chars().for_each(&mut *push),
            'ß' => "ss".chars().for_each(&mut *push),
            '’' | '‘' => push('\''),
            piece if is_combining_mark(piece) => {}
            piece => push(piece),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_case_accents_ligatures_and_typographic_apostrophes() {
        for (text, expected) in [
            ("Réserver L’HÔTEL à Évian", "reserver l'hotel a evian"),
            ("Œufs, cœur, Lætitia", "oeufs, coeur, laetitia"),
            ("ÇA où Noël", "ca ou noel"),
            ("e\u{301}te\u{301}", "ete"),
            ("100 % C++", "100 % c++"),
        ] {
            assert_eq!(FoldedText::of(text).as_str(), expected);
        }
    }

    #[test]
    fn finds_the_original_characters() {
        let found = |text: &str, searched: &str| {
            find_folded(text, &FoldedText::of(searched)).map(|range| text[range].to_owned())
        };
        assert_eq!(found("Un bon CŒUR", "coeur").as_deref(), Some("CŒUR"));
        assert_eq!(found("Un bon cœur", "o").as_deref(), Some("o"));
        assert_eq!(found("cœur", "e").as_deref(), Some("œ"));
        assert_eq!(found("👍 Été", "ete").as_deref(), Some("Été"));
        assert_eq!(found("Été", "hiver"), None);
        assert_eq!(found("Été", ""), None);
    }
}
