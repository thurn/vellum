//! Printed facts used to evaluate a deck's color requirements.

use crate::{Color, ColorSet, Record};

/// Color allowances a card grants to the deck it leads.
pub struct DeckColorRules(Vec<Rulebreaker>);

/// The requirements of one library entry, relative to the leaders' identity.
#[derive(Default)]
pub struct ColorRequirements {
    pub marked: bool,
    pub identity: bool,
    pub land_type: bool,
    pub extra_spell_colors: ColorSet,
}

impl DeckColorRules {
    pub fn new(leaders: &[Record]) -> Self {
        Self(rulebreakers(leaders))
    }

    /// Some commanders waive the format's maximum while keeping the minimum.
    pub fn allows_oversized_deck(&self) -> bool {
        self.0.contains(&Rulebreaker::NoMaximumDeckSize)
    }

    pub fn requirements(
        &self,
        card: &Record,
        marks: ColorSet,
        identity: ColorSet,
    ) -> ColorRequirements {
        let type_line = type_line(card);
        let types = types(type_line);
        if rulebreakers_exempt(&self.0, card, &types, types.contains(&"Basic")) {
            return ColorRequirements::default();
        }
        let outside: ColorSet = card
            .color_identity()
            .iter()
            .filter(|&color| !identity.contains(color))
            .collect();
        let extra_spell = self
            .0
            .contains(&Rulebreaker::InstantSorceryOneExtraColorAndBasicLands)
            && (types.contains(&"Instant") || types.contains(&"Sorcery"));
        ColorRequirements {
            marked: !marks.is_subset_of(identity),
            identity: !extra_spell && !outside.is_empty(),
            land_type: !land_type_colors(type_line).is_subset_of(identity),
            extra_spell_colors: if extra_spell {
                outside
            } else {
                ColorSet::EMPTY
            },
        }
    }
}

/// The colors a leader could choose for an already recorded deck. Invalid recorded
/// decks still get the choices with the fewest broken color requirements.
pub fn recorded_deck_color_choices(leaders: &[Record], library: &[(Record, ColorSet)]) -> ColorSet {
    if !leaders.iter().any(chooses_color) {
        return ColorSet::EMPTY;
    }
    let rules = DeckColorRules::new(leaders);
    let score = |color| {
        let identity = deck_identity(leaders, Some(color));
        let mut extra = ColorSet::EMPTY;
        let mut failures = 0;
        for (card, marks) in library {
            let requirements = rules.requirements(card, *marks, identity);
            failures += usize::from(requirements.marked)
                + usize::from(requirements.identity)
                + usize::from(requirements.land_type);
            for color in requirements.extra_spell_colors.iter() {
                extra.insert(color);
            }
        }
        failures + usize::from(extra.iter().count() > 1)
    };
    let scores = Color::ALL.map(score);
    let fewest = scores.into_iter().min();
    Color::ALL
        .into_iter()
        .zip(scores)
        .filter_map(|(color, score)| (Some(score) == fewest).then_some(color))
        .collect()
}

/// CR 702.124c refers to the combined color identities of both commanders.
/// CR 903.4b includes a color chosen as the deck is built.
pub fn deck_identity(leaders: &[Record], chosen: Option<Color>) -> ColorSet {
    leaders
        .iter()
        .flat_map(|card| card.color_identity().iter())
        .chain(chosen)
        .collect()
}

/// Whether the commander `card` says "choose a color before the game begins", after an ability word
/// or flavor word if it has one.
pub fn chooses_color(card: &Record) -> bool {
    card.faces.iter().any(|face| {
        face.oracle_text.as_deref().is_some_and(|text| {
            text.contains(&format!(
                "If {} is your commander, choose a color before the game begins.",
                face.name
            ))
        })
    })
}

/// The card that a deck's entry names and the colors marked on it, which `vellum_card::DeckEntry`
/// writes after the name: "Cryptic Spires \[WU\]". An entry it would not read is a name as it
/// stands.
pub fn marked_colors(entry: &str) -> (&str, ColorSet) {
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
pub fn colors_to_mark(card: &Record) -> usize {
    let asks = card.faces.iter().any(|face| {
        (face.oracle_text.as_deref())
            .is_some_and(|text| text.starts_with("As you create your deck, circle two of the "))
    });
    if asks { 2 } else { 0 }
}

pub fn type_line(card: &Record) -> &str {
    card.faces
        .first()
        .map_or("", |face| face.type_line.as_str())
}

/// The words of a type line, supertypes, types and subtypes together.
pub fn types(type_line: &str) -> Vec<&str> {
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
