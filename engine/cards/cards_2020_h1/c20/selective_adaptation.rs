// Generated from the card store by `just card header`: notes go below the end marker.
//! Selective Adaptation {4}{G}{G}
//! Sorcery
//!
//! Reveal the top seven cards of your library. Choose from among them a card with flying, a card
//! with first strike, and so on for double strike, deathtouch, haste, hexproof, indestructible,
//! lifelink, menace, reach, trample, and vigilance. Put one of the chosen cards onto the
//! battlefield, the other chosen cards into your hand, and the rest into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KINDS: Filter = Filter::AnyOf(&[
    Filter::Keywords(Keywords::FLYING),
    Filter::Keywords(Keywords::FIRST_STRIKE),
    Filter::Keywords(Keywords::DOUBLE_STRIKE),
    Filter::Keywords(Keywords::DEATHTOUCH),
    Filter::Keywords(Keywords::HASTE),
    Filter::Keywords(Keywords::HEXPROOF),
    Filter::Keywords(Keywords::INDESTRUCTIBLE),
    Filter::Keywords(Keywords::LIFELINK),
    Filter::Keywords(Keywords::MENACE),
    Filter::Keywords(Keywords::REACH),
    Filter::Keywords(Keywords::TRAMPLE),
    Filter::Keywords(Keywords::VIGILANCE),
]);

pub static CARD: CardDef = Printed::SelectiveAdaptation
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(7),
        take: Taken::OneOfEachThenOne {
            kinds: &KINDS,
            first: PutTo::Battlefield { tapped: false },
            others: PutTo::Hand { reveal: false },
        },
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
