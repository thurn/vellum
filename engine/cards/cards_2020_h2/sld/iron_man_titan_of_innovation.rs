// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Man, Titan of Innovation {3}{U}{R}
//! Legendary Artifact Creature — Human Hero, 4/4
//!
//! Flying, haste
//! Genius Industrialist — Whenever Iron Man attacks, create a Treasure token, then you may
//! sacrifice a noncreature artifact. If you do, search your library for an artifact card with mana
//! value equal to 1 plus the sacrificed artifact's mana value, put it onto the battlefield tapped,
//! then shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::IronManTitanOfInnovation
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[whenever_attacks(&sequence(&[
        create_tokens(you(), &TREASURE, 1),
        may(
            you(),
            &sacrifice_chosen(
                you(),
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                ]),
                1,
            ),
        ),
        if_then(
            Condition::Did,
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::Equal,
                        StatValue::Amount(&Amount::Plus(
                            1,
                            &Amount::ManaValue(Objects::Sacrificed),
                        )),
                    ),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Genius Industrialist")])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
