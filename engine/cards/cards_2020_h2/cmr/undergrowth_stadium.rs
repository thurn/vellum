// Generated from the card store by `just card header`: notes go below the end marker.
//! Undergrowth Stadium
//! Land
//!
//! This land enters tapped unless you have two or more opponents.
//! {T}: Add {B} or {G}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndergrowthStadium
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Compare(
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Comparison::LessThan,
            Amount::Fixed(2),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STADIUM: &str = Card::UndergrowthStadium;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("It enters tapped with one opponent")
            .hand(P0, &[STADIUM])
            .actions(&[ME.plays(STADIUM), ME.tapped(STADIUM, 1)]),
        Scenario::new("It enters untapped with two opponents")
            .seats(3)
            .hand(P0, &[STADIUM])
            .actions(&[ME.plays(STADIUM), ME.tapped(STADIUM, 0)]),
    ];
}
