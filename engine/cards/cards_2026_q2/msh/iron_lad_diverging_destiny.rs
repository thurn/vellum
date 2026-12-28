// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Lad, Diverging Destiny {2}{U}
//! Legendary Artifact Creature — Human Hero, 2/2
//!
//! Flying, vigilance
//! You may look at the top card of your library any time.
//! {T}: Reveal the top card of your library. If it's an artifact card, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronLadDivergingDestiny
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::TAP).effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            if_then(
                Condition::Is(those(), Filter::Types(Types::ARTIFACT)),
                &draw(you(), 1),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
