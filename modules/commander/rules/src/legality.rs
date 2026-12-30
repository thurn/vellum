//! Commander deck construction rules (CR 702.124, CR 702.139a, CR 903.3–5).

use std::collections::BTreeSet;

use vellum_module::{
    CardFacts, CardRecord as Record, Color, ColorSet, DeckColorRules, DeckList, DeckRole, Msg,
    chooses_color, colors_to_mark, deck_identity, is_legendary_type_line, marked_colors, type_line,
    types,
};

use crate::words;

#[derive(Clone, Copy)]
struct Deck<'a> {
    commanders: &'a [&'a str],
    list: &'a [(u8, &'a str)],
    companions: &'a [&'a str],
}

/// Check every deck-construction rule. A commander whose color is chosen may use
/// any color that makes the deck legal. If none does, report the violations for
/// the choice that breaks the fewest rules, in the order colors are printed.
pub(crate) fn validate(lists: &[DeckList<'_>], facts: &dyn CardFacts) -> Vec<Msg> {
    let picks = cards_with_role(lists, DeckRole::Commander);
    if !picks
        .iter()
        .any(|name| facts.card(name).is_some_and(|card| chooses_color(&card)))
    {
        return validate_with_color(lists, facts, None);
    }
    Color::ALL
        .into_iter()
        .map(|color| validate_with_color(lists, facts, Some(color)))
        .min_by_key(Vec::len)
        .unwrap_or_default()
}

fn cards_with_role<'a>(lists: &[DeckList<'a>], role: DeckRole) -> Vec<&'a str> {
    lists
        .iter()
        .filter(|list| list.role == role)
        .flat_map(|list| {
            list.cards
                .iter()
                .flat_map(|&(count, name)| std::iter::repeat_n(name, usize::from(count)))
        })
        .collect()
}

/// Check the same rules using a specific pregame color choice (CR 903.4b).
pub fn validate_with_color(
    lists: &[DeckList<'_>],
    facts: &dyn CardFacts,
    chosen: Option<Color>,
) -> Vec<Msg> {
    let commanders = cards_with_role(lists, DeckRole::Commander);
    let companions = cards_with_role(lists, DeckRole::Companion);
    let library: Vec<_> = lists
        .iter()
        .filter(|list| list.role == DeckRole::Library)
        .flat_map(|list| list.cards.iter().copied())
        .collect();
    validate_deck(
        &Deck {
            commanders: &commanders,
            list: &library,
            companions: &companions,
        },
        facts,
        chosen,
    )
}

fn validate_deck(deck: &Deck<'_>, facts: &dyn CardFacts, chosen: Option<Color>) -> Vec<Msg> {
    let mut errors = Vec::new();
    let mut commanders = Vec::new();
    let mut seen = BTreeSet::new();
    for &name in deck.commanders {
        match facts.card(name) {
            Some(commander) => commanders.push(commander),
            None => errors.push(words::unknown_commander(name).into()),
        }
        if !seen.insert(name) {
            errors.push(words::rule_903_5b_repeated(name).into());
        }
    }
    let all_known = commanders.len() == deck.commanders.len();
    if deck.commanders.len() > 2 {
        errors.push(
            words::rule_702_124g_too_many_commanders(deck.commanders.len().to_string()).into(),
        );
    } else if all_known {
        check_commanders(&commanders, &mut errors);
    }
    let rules = DeckColorRules::new(&commanders);
    check_deck_size(deck, rules.allows_oversized_deck(), all_known, &mut errors);
    let identity = deck_identity(&commanders, chosen);
    if all_known && chosen.is_some() && !commanders.iter().any(chooses_color) {
        errors.push(words::rule_903_4b_no_color_choice().into());
    }
    let mut extra_spell_colors = ColorSet::EMPTY;
    for &(count, entry) in deck.list {
        let (name, marks) = marked_colors(entry);
        let Some(card) = facts.card(name) else {
            errors.push(words::unknown_card(name).into());
            continue;
        };
        // CR 903.5b limits each nonbasic name unless the card says otherwise (CR 101.1).
        let limit = copies_allowed(&card);
        let repeated = !seen.insert(name);
        let too_many = if limit == 1 {
            count > 1 || repeated
        } else {
            deck.list
                .iter()
                .filter(|&&(_, other)| marked_colors(other).0 == name)
                .map(|&(number, _)| u32::from(number))
                .sum::<u32>()
                > limit
        };
        if too_many && !types(type_line(&card)).contains(&"Basic") {
            errors.push(words::rule_903_5b_repeated(name).into());
        }
        // CR 207.5 includes each circled color in the card's printed rules text.
        let (marked, asked) = (marks.iter().count(), colors_to_mark(&card));
        if marked != asked {
            errors.push(
                words::rule_207_5_marked_count(name, marked.to_string(), asked.to_string()).into(),
            );
        }
        if all_known {
            let colors = rules.requirements(&card, marks, identity);
            if colors.marked {
                errors.push(words::rule_903_5c_marked_identity(name).into());
            }
            if colors.identity {
                errors.push(words::rule_903_5c_identity(name).into());
            }
            if colors.land_type {
                errors.push(words::rule_903_5d_land_type(name).into());
            }
            for color in colors.extra_spell_colors.iter() {
                extra_spell_colors.insert(color);
            }
        }
    }
    if extra_spell_colors.iter().count() > 1 {
        errors.push(words::rule_903_5c_extra_spell_colors().into());
    }
    if deck.companions.len() > 1 {
        errors.push(words::rule_702_139a_too_many_companions().into());
    }
    for &name in deck.companions {
        check_companion(
            name,
            facts,
            all_known.then_some(identity),
            &seen,
            &mut errors,
        );
    }
    errors
}

/// CR 903.5a and CR 702.124b count the commanders toward the 100-card deck.
/// A Rulebreaker card can waive the maximum (CR 101.1).
fn check_deck_size(deck: &Deck<'_>, unlimited: bool, known: bool, errors: &mut Vec<Msg>) {
    let size = deck.commanders.len()
        + deck
            .list
            .iter()
            .map(|&(count, _)| usize::from(count))
            .sum::<usize>();
    if size < 100 && (unlimited || !known) {
        errors.push(words::rule_903_5a_too_small(size.to_string()).into());
    } else if known && !unlimited && size != 100 {
        errors.push(words::rule_903_5a_exact_size(size.to_string()).into());
    }
}

/// CR 702.139a: "Companion is a keyword ability that functions outside the game." A companion
/// follows the Commander variant's singleton and color identity rules (CR 903.5b, CR 903.5c)
/// beside the deck. Whether the deck, commander included, fulfills its condition is checked
/// by the engine before the game (`State::companion_choices`), which has the definitions.
fn check_companion(
    name: &str,
    facts: &dyn CardFacts,
    identity: Option<ColorSet>,
    deck: &BTreeSet<&str>,
    errors: &mut Vec<Msg>,
) {
    let Some(card) = facts.card(name) else {
        errors.push(words::unknown_companion(name).into());
        return;
    };
    let has_companion = card.faces.first().is_some_and(|face| {
        face.oracle_text
            .as_deref()
            .is_some_and(|text| text.lines().any(|line| line.starts_with("Companion — ")))
    });
    if !has_companion {
        errors.push(words::rule_702_139a_no_companion(name).into());
    }
    if deck.contains(name) {
        errors.push(words::rule_903_5b_repeated(name).into());
    }
    if identity.is_some_and(|identity| !card.color_identity().is_subset_of(identity)) {
        errors.push(words::rule_903_5c_identity(name).into());
    }
}

/// Checks that the cards may be a deck's commanders together: one card that may lead a deck, or
/// two that a partner ability pairs.
///
/// CR 702.124g: "Notably, no partner ability or combination of partner abilities can ever let a
/// player have more than two commanders."
fn check_commanders(commanders: &[Record], errors: &mut Vec<Msg>) {
    match commanders {
        [] => errors.push(words::rule_903_3_missing_commander().into()),
        [commander] => check_commander(commander, errors),
        [a, b] => {
            // A Background is no creature, so only its partner is checked as a commander is.
            for (card, other) in [(a, b), (b, a)] {
                if !(is_background(card) && has_partner(other, &Partner::Background)) {
                    check_commander(card, errors);
                }
            }
            if !may_pair(a, b) {
                errors.push(words::rule_702_124_partner(a.name.as_str(), b.name.as_str()).into());
            }
        }
        _ => unreachable!("the deck's commander count is checked before pairing"),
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
fn check_commander(card: &Record, errors: &mut Vec<Msg>) {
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
        errors.push(words::rule_903_3_ineligible(card.name.as_str()).into());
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
