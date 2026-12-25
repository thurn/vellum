// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Ikoria {X}{G}{G}
//! Battle — Siege, defense 6
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, search your library and/or graveyard for a non-Human creature card with
//! mana value X or less and put it onto the battlefield. If you search your library this way,
//! shuffle.
//!
//! Zilortha, Apex of Ikoria
//! Legendary Creature — Dinosaur, 8/8
//!
//! Reach
//! For each non-Human creature you control, you may have that creature assign its combat damage as
//! though it weren't blocked.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfIkoria,
    PrintedShape::InvasionOfIkoria,
    &[
        Printed::InvasionOfIkoria.abilities(&[
            Ability::siege(),
            when_enters(&Effect::SearchZones {
                searcher: you(),
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Subtype(Subtype::Human)),
                    mana_value_at_most_x(),
                ]),
                count: Amount::Fixed(1),
                found: Found::OntoBattlefield,
                either: true,
            }),
        ]),
        Printed::ZilorthaApexOfIkoria
            .keywords(Keywords::REACH)
            .abilities(&[Ability::rule_change(&assigns_combat_damage(
                permanents(Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Subtype(Subtype::Human)),
                    yours(),
                ])),
                Assigns::AsThoughUnblocked,
            ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
