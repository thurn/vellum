//! Alternatives that say what they share once: "artifact or enchantment with mana value 3 or
//! less", "creature or planeswalker that's green or white" and "a Knight, Aura, or legendary
//! artifact card", where the definition gives each alternative a whole filter of its own.

use super::{Kind, Noun};
use crate::render::words::{list, with_article};

/// The color pairs Oracle text says in the other order than white, blue, black, red, green.
const REVERSED_PAIRS: [[&str; 2]; 3] = [["white", "red"], ["white", "green"], ["blue", "green"]];

impl Noun {
    /// The words of the alternatives, each said by `say`, joined by `joiner`, with the words
    /// after the noun that every alternative ends in, and a color that every one of them has,
    /// said once.
    pub(super) fn alternatives_phrase(
        &self,
        kind: Kind,
        say: impl Fn(&Noun) -> String,
        joiner: &str,
    ) -> String {
        let (bare, color, tail) = self.without_shared(kind);
        let each: Vec<String> = bare.iter().map(say).collect();
        with_shared(list(&each, joiner), color, tail)
    }

    /// One of the alternatives, with its article. Plain kinds before a head noun share one
    /// article and the noun: "a Knight, Aura, or legendary artifact card".
    pub(super) fn indefinite_alternatives(&self, kind: Kind) -> String {
        let (bare, color, tail) = self.without_shared(kind);
        let plain = |one: &Noun| {
            one.alternatives.is_empty() && one.suffixes.is_empty() && !one.token
        };
        if let Some(head) = Noun::head(kind)
            && let Some((last, rest)) = bare.split_last()
            && plain(last)
            && !last.kinds.is_empty()
            && rest
                .iter()
                .all(|one| plain(one) && one.adjectives.is_empty() && one.kinds.len() == 1)
        {
            let mut each: Vec<String> = rest.iter().map(|one| one.kinds[0].clone()).collect();
            let mut words = last.adjectives.clone();
            words.push(list(&last.kinds, "or"));
            each.push(words.join(" "));
            let listed = with_article(&list(&each, "or"));
            return with_shared(format!("{listed} {head}"), color, tail);
        }
        let each: Vec<String> = bare.iter().map(|one| one.indefinite(kind)).collect();
        with_shared(list(&each, "or"), color, tail)
    }

    /// The alternatives without what all of them say, then the color they all have and the
    /// words they all end in.
    fn without_shared(&self, kind: Kind) -> (Vec<Noun>, Option<String>, Vec<String>) {
        let mut bare: Vec<Noun> = self.alternatives.clone();
        let mut tail = Vec::new();
        while bare.len() > 1
            && let Some(last) = bare[0].suffixes.last().map(|s| s.text(false).to_owned())
            && bare
                .iter()
                .all(|one| one.suffixes.last().is_some_and(|s| s.text(false) == last))
        {
            for one in &mut bare {
                one.suffixes.pop();
            }
            tail.insert(0, last);
        }
        let color = (bare.len() > 1 && kind != Kind::Player)
            .then(|| bare[0].adjectives.clone())
            .filter(|adjectives| matches!(adjectives.as_slice(), [one] if two_colors(one).is_some()))
            .filter(|adjectives| bare.iter().all(|one| one.adjectives == *adjectives))
            .and_then(|adjectives| two_colors(&adjectives[0]));
        if color.is_some() {
            for one in &mut bare {
                one.adjectives.clear();
            }
        }
        (bare, color, tail)
    }
}

/// "green or white" for the adjective "white or green".
fn two_colors(adjective: &str) -> Option<String> {
    let (first, second) = adjective.split_once(" or ")?;
    let colors = ["white", "blue", "black", "red", "green"];
    if !colors.contains(&first) || !colors.contains(&second) {
        return None;
    }
    Some(if REVERSED_PAIRS.contains(&[first, second]) {
        format!("{second} or {first}")
    } else {
        adjective.to_owned()
    })
}

fn with_shared(mut said: String, color: Option<String>, tail: Vec<String>) -> String {
    if let Some(color) = color {
        said = format!("{said} that's {color}");
    }
    for suffix in tail {
        said = format!("{said} {suffix}");
    }
    said
}
