// Generated from the card store by `just card header`: notes go below the end marker.
//! Golos, Tireless Pilgrim {5}
//! Legendary Artifact Creature — Scout, 3/5
//!
//! When Golos enters, you may search your library for a land card, put that card onto the
//! battlefield tapped, then shuffle.
//! {2}{W}{U}{B}{R}{G}: Exile the top three cards of your library. You may play them this turn
//! without paying their mana costs.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolosTirelessPilgrim
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Types(Types::LAND),
                Found::OntoBattlefieldTapped,
            ),
        )),
        Ability::activated(Cost::of(mana("{2}{W}{U}{B}{R}{G}"), &[])).effect(&sequence(&[
            exile(top_of_library(&you(), 3)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().free(),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
