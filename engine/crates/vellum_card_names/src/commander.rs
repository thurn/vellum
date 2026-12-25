//! Commander deck validation.
//!
//! Implements: CR 702.124, CR 702.139a, CR 903.3, CR 903.3a, CR 903.5a, CR 903.5b, CR 903.5c, CR 903.5d.

use std::collections::HashSet;

use vellum_card_store::facts::is_legendary_type_line;
use vellum_card_store::{Color, ColorSet, Record, STORE};

/// A Commander deck: its one or two commanders and the other cards.
#[derive(Clone, Copy, Debug)]
pub struct Deck<'a> {
    /// The card designated as the commander, or the two a partner ability pairs, which are not
    /// in `list`.
    pub commanders: &'a [&'a str],
    /// The other cards, as counts of card names.
    pub list: &'a [(u8, &'a str)],
    /// The companion, a card outside the 100 (CR 702.139a).
    pub companion: Option<&'a str>,
}

/// Checks a Commander deck against the deck construction rules, and returns a message for every
/// rule it breaks.
///
/// # Errors
///
/// Returns every violation found, one message each.
pub fn validate_commander(deck: &Deck<'_>) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

    // CR 903.5a: "Each deck must contain exactly 100 cards, including its commander. In other
    // words, the minimum deck size and the maximum deck size are both 100."
    // CR 702.124b: "Your deck must contain exactly 100 cards, including its two commanders."
    let size: usize = deck.commanders.len()
        + deck
            .list
            .iter()
            .map(|&(n, _)| usize::from(n))
            .sum::<usize>();
    if size != 100 {
        errors.push(format!("903.5a: the deck has {size} cards, not 100"));
    }

    let mut commanders = Vec::new();
    let mut seen: HashSet<&str> = HashSet::new();
    for &name in deck.commanders {
        let Some(commander) = STORE.card(name) else {
            errors.push(format!("unknown commander {name}"));
            return Err(errors);
        };
        commanders.push(commander);
        if !seen.insert(name) {
            errors.push(format!("903.5b: {name} appears more than once"));
        }
    }
    check_commanders(&commanders, &mut errors);
    // CR 702.124c: "A rule or effect that refers to your commander’s color identity refers to
    // the combined color identities of your two commanders."
    let identity: ColorSet = commanders
        .iter()
        .flat_map(|commander| commander.color_identity().iter())
        .collect();

    for &(count, name) in deck.list {
        let Some(card) = STORE.card(name) else {
            errors.push(format!("unknown card {name}"));
            continue;
        };
        let type_line = type_line(&card);
        let basic = is_basic(type_line);
        // CR 903.5b: "Other than basic lands, each card in a Commander deck must have a
        // different English name." A card's own text raises that number (see CR 101.1).
        let limit = copies_allowed(&card);
        let repeated = !seen.insert(name);
        let copies: u32 = deck
            .list
            .iter()
            .filter(|&&(_, other)| other == name)
            .map(|&(n, _)| u32::from(n))
            .sum();
        let too_many = if limit == 1 {
            count > 1 || repeated
        } else {
            copies > limit
        };
        if !basic && too_many {
            errors.push(format!("903.5b: {name} appears more than once"));
        }
        // CR 903.5c: "A card can be included in a Commander deck only if every color in its
        // color identity is also found in the color identity of the deck's commander."
        if !card.color_identity().is_subset_of(identity) {
            errors.push(format!(
                "903.5c: {name} is outside the commander's color identity"
            ));
        }
        // CR 903.5d: "A card with a basic land type may be included in a Commander deck only if
        // each color of mana it could produce is included in the commander's color identity."
        let off_color = !land_type_colors(type_line).is_subset_of(identity);
        if off_color {
            errors.push(format!(
                "903.5d: {name} has a basic land type for a color outside the commander's"
            ));
        }
    }
    if let Some(name) = deck.companion {
        check_companion(name, identity, &seen, &mut errors);
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// How many cards of this name the deck may hold: one, unless the card says otherwise, as
/// Nazgûl's "A deck can have up to nine cards named Nazgûl." does ([CR 101.1]): "Whenever a
/// card’s text directly contradicts these rules, the card takes precedence."
///
/// [CR 101.1]: https://yawgatog.com/resources/magic-rules/#R1011
fn copies_allowed(card: &Record) -> u32 {
    let says = |words: &str| {
        card.faces.iter().any(|face| {
            face.oracle_text
                .as_deref()
                .is_some_and(|text| text.lines().any(|line| line.starts_with(words)))
        })
    };
    if says("A deck can have any number of cards named ") {
        u32::MAX
    } else if says("A deck can have up to nine cards named ") {
        9
    } else if says("A deck can have up to seven cards named ") {
        7
    } else {
        1
    }
}

/// CR 702.139a: "Companion is a keyword ability that functions outside the game." A companion
/// follows the Commander variant's singleton and color identity rules (CR 903.5b, CR 903.5c)
/// beside the deck. Whether the deck, commander included, fulfills its condition is checked
/// by the engine before the game (`State::companion_choices`), which has the definitions.
fn check_companion(name: &str, identity: ColorSet, deck: &HashSet<&str>, errors: &mut Vec<String>) {
    let Some(card) = STORE.card(name) else {
        errors.push(format!("unknown companion {name}"));
        return;
    };
    let has_companion = card.faces.first().is_some_and(|face| {
        face.oracle_text
            .as_deref()
            .is_some_and(|text| text.lines().any(|line| line.starts_with("Companion — ")))
    });
    if !has_companion {
        errors.push(format!("702.139a: {name} has no companion ability"));
    }
    if deck.contains(name) {
        errors.push(format!("903.5b: {name} appears more than once"));
    }
    if !card.color_identity().is_subset_of(identity) {
        errors.push(format!(
            "903.5c: {name} is outside the commander's color identity"
        ));
    }
}

/// Checks that the cards may be a deck's commanders together: one card that may lead a deck, or
/// two that a partner ability pairs.
///
/// CR 702.124g: "Notably, no partner ability or combination of partner abilities can ever let a
/// player have more than two commanders."
fn check_commanders(commanders: &[Record], errors: &mut Vec<String>) {
    match commanders {
        [] => errors.push("903.3: the deck has no commander".to_owned()),
        [commander] => check_commander(commander, errors),
        [a, b] => {
            // A Background is no creature, so only its partner is checked as a commander is.
            for (card, other) in [(a, b), (b, a)] {
                if !(is_background(card) && has_partner(other, &Partner::Background)) {
                    check_commander(card, errors);
                }
            }
            if !may_pair(a, b) {
                errors.push(format!(
                    "702.124: no partner ability pairs {} with {}",
                    a.name, b.name
                ));
            }
        }
        more => errors.push(format!("702.124g: the deck has {} commanders", more.len())),
    }
}

/// A partner ability, as a line of a card's Oracle text gives it (CR 702.124a).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Partner {
    /// "Partner".
    Plain,
    /// "Partner—[text]", with its text.
    Variant(String),
    /// "Partner with [name]", with the name.
    With(String),
    /// "Choose a Background".
    Background,
    /// "Doctor's companion".
    Doctor,
}

/// The partner abilities `card` has, each on a line of its own before any reminder text.
fn partners(card: &Record) -> Vec<Partner> {
    let lines = card
        .faces
        .first()
        .and_then(|face| face.oracle_text.as_deref())
        .unwrap_or_default()
        .lines();
    lines
        .filter_map(|line| {
            let keyword = line.split(" (").next().unwrap_or(line);
            if let Some(text) = keyword.strip_prefix("Partner—") {
                return Some(Partner::Variant(text.to_lowercase()));
            }
            if let Some(name) = keyword.strip_prefix("Partner with ") {
                return Some(Partner::With(name.to_owned()));
            }
            match keyword {
                "Partner" => Some(Partner::Plain),
                "Choose a Background" => Some(Partner::Background),
                "Doctor's companion" => Some(Partner::Doctor),
                // CR 702.124i lists "partner—Friends forever" among the variants, and some
                // cards print it as "Friends forever".
                "Friends forever" => Some(Partner::Variant("friends forever".to_owned())),
                _ => None,
            }
        })
        .collect()
}

fn has_partner(card: &Record, partner: &Partner) -> bool {
    partners(card).contains(partner)
}

/// Whether a partner ability of either card lets the two be a deck's commanders together.
fn may_pair(a: &Record, b: &Record) -> bool {
    // CR 702.124f: "Different partner abilities are distinct from one another and cannot be
    // combined." So each ability is tried alone, by its own requirement.
    let one_way = |card: &Record, other: &Record| {
        partners(card).iter().any(|partner| match partner {
            // CR 702.124h: "each of them has partner". CR 702.124i: "each of them has the same
            // ‘partner—[text]’ ability".
            Partner::Plain | Partner::Variant(_) => has_partner(other, partner),
            // CR 702.124j: "each has a ‘partner with [name]’ ability with the other’s name".
            Partner::With(name) => {
                *name == other.name && has_partner(other, &Partner::With(card.name.clone()))
            }
            // CR 702.124k: "one of them is this card and the other is a legendary Background
            // enchantment card".
            Partner::Background => is_background(other),
            // CR 702.124m: "one of them is this card and the other is a legendary Time Lord Doctor
            // creature card that has no other creature types".
            Partner::Doctor => is_the_doctor(other),
        })
    };
    one_way(a, b) || one_way(b, a)
}

fn is_background(card: &Record) -> bool {
    let line = type_line(card);
    let types = types(line);
    is_legendary_type_line(line) && types.contains(&"Enchantment") && types.contains(&"Background")
}

fn is_the_doctor(card: &Record) -> bool {
    let line = type_line(card);
    let subtypes = line.split_once('—').map_or("", |(_, subtypes)| subtypes);
    is_legendary_type_line(line)
        && types(line).contains(&"Creature")
        && subtypes.trim() == "Time Lord Doctor"
}

/// CR 903.3: "Each deck has a legendary card designated as its commander. That card must be
/// either (a) a creature card, (b) a Vehicle card, or (c) a Spacecraft card with one or more
/// power/toughness boxes."
///
/// CR 903.3a: "Some cards have an ability that states the card can be your commander. This
/// ability modifies the rules for deck construction, and it functions before the game begins."
/// Such a card is accepted whatever its types, so the sentence is read from the Oracle text
/// in the card store.
fn check_commander(card: &Record, errors: &mut Vec<String>) {
    let Some(face) = card.faces.first() else {
        return;
    };
    let can_be_commander = card.faces.iter().any(|face| {
        face.oracle_text.as_deref().is_some_and(|text| {
            text.lines()
                .any(|line| line == format!("{} can be your commander.", face.name))
        })
    });
    if can_be_commander {
        return;
    }
    let types = types(&face.type_line);
    // CR 903.3 reads the card outside the game, where an ability such as "As long as this
    // card isn't on the battlefield, it's a 1/1 Insect creature" makes it a creature card.
    let creature_in_deck = face.oracle_text.as_deref().is_some_and(|text| {
        text.lines().any(|line| {
            line.starts_with("As long as ")
                && line.contains(" isn't on the battlefield, it's a ")
                && line.contains(" creature ")
        })
    });
    let has = |word: &str| types.contains(&word) || (word == "Creature" && creature_in_deck);
    let legal_type = has("Creature")
        || has("Vehicle")
        || (has("Spacecraft") && face.power.is_some() && face.toughness.is_some());
    if !is_legendary_type_line(&face.type_line) || !legal_type {
        errors.push(format!(
            "903.3: {} is not a legendary creature, Vehicle or Spacecraft",
            card.name
        ));
    }
}

fn type_line(card: &Record) -> &str {
    card.faces
        .first()
        .map_or("", |face| face.type_line.as_str())
}

/// The words of a type line, supertypes, types and subtypes together.
fn types(type_line: &str) -> Vec<&str> {
    type_line
        .split(|c: char| c.is_whitespace() || c == '—' || c == '/')
        .filter(|word| !word.is_empty())
        .collect()
}

fn is_basic(type_line: &str) -> bool {
    types(type_line).contains(&"Basic")
}

/// The colors of the basic land types in a type line (CR 305.6: each basic land type gives the
/// ability to tap for its color of mana).
fn land_type_colors(type_line: &str) -> ColorSet {
    types(type_line)
        .into_iter()
        .filter_map(|word| match word {
            "Plains" => Some(Color::White),
            "Island" => Some(Color::Blue),
            "Swamp" => Some(Color::Black),
            "Mountain" => Some(Color::Red),
            "Forest" => Some(Color::Green),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests;
