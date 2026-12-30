//! Commander deck validation.
//!
//! Implements: CR 702.124, CR 702.139a, CR 903.3, CR 903.3a, CR 903.4b, CR 903.5a, CR 903.5b, CR 903.5c, CR 903.5d.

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
///
/// A commander whose color its owner chooses counts as colorless here
/// ([`validate_commander_with_color`]).
pub fn validate_commander(deck: &Deck<'_>) -> Result<(), Vec<String>> {
    validate_commander_with_color(deck, None)
}

/// [`validate_commander`] of a deck whose commander is the color `chosen`, as Clara Oswald's owner
/// chooses it: "If Clara Oswald is your commander, choose a color before the game begins." (see
/// CR 903.4b: "that choice applies during deck construction and throughout the game ... That choice
/// affects the commander's color identity.") A deck whose commanders ask for no color can't
/// choose one.
///
/// # Errors
///
/// Returns every violation found, one message each.
pub fn validate_commander_with_color(
    deck: &Deck<'_>,
    chosen: Option<Color>,
) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();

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
    let rulebreakers = rulebreakers(&commanders);
    let no_max_deck_size = rulebreakers.contains(&Rulebreaker::NoMaximumDeckSize);
    let one_extra_instant_sorcery_color =
        rulebreakers.contains(&Rulebreaker::InstantSorceryOneExtraColorAndBasicLands);

    check_deck_size(deck, no_max_deck_size, &mut errors);

    // CR 702.124c: "A rule or effect that refers to your commander’s color identity refers to
    // the combined color identities of your two commanders."
    let identity: ColorSet = commanders
        .iter()
        .flat_map(|commander| commander.color_identity().iter())
        .chain(chosen)
        .collect();
    if chosen.is_some() && !commanders.iter().any(chooses_color) {
        errors.push("903.4b: no commander has its color chosen".to_owned());
    }
    let mut extra_instant_sorcery_colors = ColorSet::EMPTY;

    for &(count, entry) in deck.list {
        let (name, marks) = marked_colors(entry);
        let Some(card) = STORE.card(name) else {
            errors.push(format!("unknown card {name}"));
            continue;
        };
        let type_line = type_line(&card);
        let card_types = types(type_line);
        let basic = card_types.contains(&"Basic");
        // CR 903.5b: "Other than basic lands, each card in a Commander deck must have a
        // different English name." A card's own text raises that number (see CR 101.1).
        let limit = copies_allowed(&card);
        let repeated = !seen.insert(name);
        let copies: u32 = deck
            .list
            .iter()
            .filter(|&&(_, other)| marked_colors(other).0 == name)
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
        // CR 207.5: "The mana symbol of each circled color is considered part of that card’s
        // printed rules text (see rule 613.1) and affects that card’s color identity (see rule
        // 903.4)."
        let (marked, asked) = (marks.iter().count(), colors_to_mark(&card));
        if marked != asked {
            errors.push(format!(
                "207.5: {name} has {marked} marked colors, not {asked}"
            ));
        }
        // CR 101.1: a Rulebreaker ability may exempt this card from CR 903.5c and CR 903.5d.
        if !rulebreakers_exempt(&rulebreakers, &card, &card_types, basic) {
            if !marks.is_subset_of(identity) {
                errors.push(format!(
                    "903.5c: a color marked on {name} is outside the commander's color identity"
                ));
            }
            check_card_identity(
                name,
                &card,
                type_line,
                &card_types,
                identity,
                one_extra_instant_sorcery_color,
                &mut extra_instant_sorcery_colors,
                &mut errors,
            );
        }
    }
    if extra_instant_sorcery_colors.iter().count() > 1 {
        errors.push(
            "903.5c: instant and sorcery cards include more than one color outside the \
             commander's color identity"
                .to_owned(),
        );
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

/// Checks how many cards the deck holds, its commanders included.
fn check_deck_size(deck: &Deck<'_>, no_max_deck_size: bool, errors: &mut Vec<String>) {
    // CR 903.5a: "Each deck must contain exactly 100 cards, including its commander. In other
    // words, the minimum deck size and the maximum deck size are both 100."
    // CR 702.124b: "Your deck must contain exactly 100 cards, including its two commanders."
    // CR 101.1: a Rulebreaker ability may remove the maximum deck size.
    let size: usize = deck.commanders.len()
        + deck
            .list
            .iter()
            .map(|&(n, _)| usize::from(n))
            .sum::<usize>();
    if no_max_deck_size {
        if size < 100 {
            errors.push(format!("903.5a: the deck has {size} cards, fewer than 100"));
        }
    } else if size != 100 {
        errors.push(format!("903.5a: the deck has {size} cards, not 100"));
    }
}

/// Whether the commander `card` says "choose a color before the game begins", after an ability word
/// or flavor word if it has one.
fn chooses_color(card: &Record) -> bool {
    card.faces.iter().any(|face| {
        face.oracle_text.as_deref().is_some_and(|text| {
            text.contains(&format!(
                "If {} is your commander, choose a color before the game begins.",
                face.name
            ))
        })
    })
}

/// The colors the owner of `deck` may choose for a commander that asks (see CR 903.4b): those
/// that leave the deck legal. A deck that breaks a rule whichever color is chosen, as a deck made
/// for a test does, may choose any that breaks the fewest. Empty for a deck whose commanders ask
/// for no color.
pub fn commander_color_choices(deck: &Deck<'_>) -> ColorSet {
    let asks = |name: &&str| STORE.card(name).is_some_and(|card| chooses_color(&card));
    if !deck.commanders.iter().any(asks) {
        return ColorSet::EMPTY;
    }
    let broken = Color::ALL.map(|color| {
        validate_commander_with_color(deck, Some(color)).map_or_else(|errors| errors.len(), |()| 0)
    });
    let fewest = broken.into_iter().min();
    (Color::ALL.into_iter().zip(broken))
        .filter(|&(_, count)| Some(count) == fewest)
        .map(|(color, _)| color)
        .collect()
}

/// Checks a non-exempt card against CR 903.5c (color identity) and CR 903.5d (basic land types),
/// accumulating any extra instant/sorcery colors allowed by a Rulebreaker commander.
#[allow(
    clippy::too_many_arguments,
    reason = "local helper for validate_commander"
)]
fn check_card_identity(
    name: &str,
    card: &Record,
    type_line: &str,
    card_types: &[&str],
    identity: ColorSet,
    one_extra_instant_sorcery_color: bool,
    extra_instant_sorcery_colors: &mut ColorSet,
    errors: &mut Vec<String>,
) {
    // CR 903.5c: "A card can be included in a Commander deck only if every color in its
    // color identity is also found in the color identity of the deck's commander."
    let off_identity: ColorSet = card
        .color_identity()
        .iter()
        .filter(|&color| !identity.contains(color))
        .collect();
    if !off_identity.is_empty() {
        if one_extra_instant_sorcery_color
            && (card_types.contains(&"Instant") || card_types.contains(&"Sorcery"))
        {
            for color in off_identity.iter() {
                extra_instant_sorcery_colors.insert(color);
            }
        } else {
            errors.push(format!(
                "903.5c: {name} is outside the commander's color identity"
            ));
        }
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

/// The card that a deck's entry names and the colors marked on it, which `vellum_card::DeckEntry`
/// writes after the name: "Cryptic Spires \[WU\]". An entry it would not read is a name as it
/// stands.
fn marked_colors(entry: &str) -> (&str, ColorSet) {
    let marked = entry
        .strip_suffix(']')
        .and_then(|marked| marked.rsplit_once(" ["));
    let Some((name, letters)) = marked else {
        return (entry, ColorSet::default());
    };
    let colors: Option<ColorSet> = (letters.chars())
        .map(|letter| Color::from_letter(letter.encode_utf8(&mut [0; 4])))
        .collect();
    match colors {
        Some(colors) if !letters.is_empty() && colors.iter().count() == letters.len() => {
            (name, colors)
        }
        _ => (entry, ColorSet::default()),
    }
}

/// How many colors the card has its player mark as they build the deck (CR 207.5).
fn colors_to_mark(card: &Record) -> usize {
    let asks = card.faces.iter().any(|face| {
        (face.oracle_text.as_deref())
            .is_some_and(|text| text.starts_with("As you create your deck, circle two of the "))
    });
    if asks { 2 } else { 0 }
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

/// A deck-construction exception granted by a commander's `Rulebreaker — ...` ability
/// ([CR 101.1], [CR 903.5a], [CR 903.5c], [CR 903.5d]).
///
/// [CR 101.1]: https://yawgatog.com/resources/magic-rules/#R1011
/// [CR 903.5a]: https://yawgatog.com/resources/magic-rules/#R9035a
/// [CR 903.5c]: https://yawgatog.com/resources/magic-rules/#R9035c
/// [CR 903.5d]: https://yawgatog.com/resources/magic-rules/#R9035d
#[derive(Clone, Debug, PartialEq, Eq)]
enum Rulebreaker {
    AnyLands,
    CreaturesMvAtLeastAndBasicLands(u32),
    SubtypeAndBasicLands(String),
    ArtifactCreaturesAndEquipmentAndBasicLands,
    InstantSorceryOneExtraColorAndBasicLands,
    NoMaximumDeckSize,
}

/// The `Rulebreaker — ...` abilities printed on the deck's commanders.
fn rulebreakers(commanders: &[Record]) -> Vec<Rulebreaker> {
    let mut found = Vec::new();
    for commander in commanders {
        for face in &commander.faces {
            let Some(text) = face.oracle_text.as_deref() else {
                continue;
            };
            for line in text.lines() {
                let Some(rest) = line.strip_prefix("Rulebreaker — ") else {
                    continue;
                };
                if rest == "A deck with this commander can have any land cards." {
                    found.push(Rulebreaker::AnyLands);
                } else if rest == "A deck with this commander has no maximum deck size." {
                    found.push(Rulebreaker::NoMaximumDeckSize);
                } else if rest
                    == "A deck with this commander can have artifact creature and Equipment cards \
                        of any color identity and any basic land cards."
                {
                    found.push(Rulebreaker::ArtifactCreaturesAndEquipmentAndBasicLands);
                } else if let Some(mv) = rest
                    .strip_prefix(
                        "A deck with this commander can have creature cards with mana value ",
                    )
                    .and_then(|s| {
                        s.strip_suffix(
                            " or greater of any color identity and any basic land cards.",
                        )
                    })
                    .and_then(|s| s.parse::<u32>().ok())
                {
                    found.push(Rulebreaker::CreaturesMvAtLeastAndBasicLands(mv));
                } else if let Some(subtype) = rest
                    .strip_prefix("A deck with this commander can have ")
                    .and_then(|s| {
                        s.strip_suffix(" cards of any color identity and any basic land cards.")
                    })
                {
                    found.push(Rulebreaker::SubtypeAndBasicLands(subtype.to_owned()));
                } else if rest.starts_with("If ")
                    && rest.ends_with(
                        " is your commander, the color identity of instant and sorcery cards in \
                         your deck can include one color of your choice not in your commander's \
                         color identity, and your deck can have any basic land cards.",
                    )
                {
                    found.push(Rulebreaker::InstantSorceryOneExtraColorAndBasicLands);
                }
            }
        }
    }
    found
}

/// Whether any `Rulebreaker` ability on the deck's commanders exempts `card` from CR 903.5c and
/// CR 903.5d.
fn rulebreakers_exempt(
    rules: &[Rulebreaker],
    card: &Record,
    card_types: &[&str],
    basic: bool,
) -> bool {
    rules.iter().any(|rule| match rule {
        Rulebreaker::AnyLands => card_types.contains(&"Land"),
        Rulebreaker::CreaturesMvAtLeastAndBasicLands(min_mv) => {
            basic || (card_types.contains(&"Creature") && card_mana_value(card) >= *min_mv)
        }
        Rulebreaker::SubtypeAndBasicLands(subtype) => {
            basic || card_types.contains(&subtype.as_str())
        }
        Rulebreaker::ArtifactCreaturesAndEquipmentAndBasicLands => {
            basic
                || (card_types.contains(&"Artifact") && card_types.contains(&"Creature"))
                || card_types.contains(&"Equipment")
        }
        Rulebreaker::InstantSorceryOneExtraColorAndBasicLands => basic,
        Rulebreaker::NoMaximumDeckSize => false,
    })
}

/// The mana value of a card from its printed mana cost (CR 202.3). Split cards sum both halves
/// (CR 709.4b); other multi-face cards use their front face.
fn card_mana_value(card: &Record) -> u32 {
    if card.layout == "split" {
        card.faces
            .iter()
            .filter_map(|face| face.mana_cost.as_deref())
            .map(mana_cost_value)
            .sum()
    } else {
        card.faces
            .first()
            .and_then(|face| face.mana_cost.as_deref())
            .map_or(0, mana_cost_value)
    }
}

fn mana_cost_value(cost: &str) -> u32 {
    let mut total = 0;
    let mut rest = cost;
    while let Some((_, after_open)) = rest.split_once('{') {
        let Some((symbol, after_close)) = after_open.split_once('}') else {
            break;
        };
        total += if matches!(symbol, "X" | "Y" | "Z") {
            0
        } else if let Ok(n) = symbol.parse::<u32>() {
            n
        } else if let Some((left, _)) = symbol.split_once('/') {
            left.parse::<u32>().unwrap_or(1)
        } else {
            1
        };
        rest = after_close;
    }
    total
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
