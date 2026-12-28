// Generated from the card store by `just card header`: notes go below the end marker.
//! Bountiful Promenade
//! Land
//!
//! This land enters tapped unless you have two or more opponents.
//! {T}: Add {G} or {W}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BountifulPromenade
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED).only_if(&Condition::Compare(
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Comparison::LessThan,
            Amount::Fixed(2),
        )),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0001,
            amount: 1,
        }),
    ])
    .card();
