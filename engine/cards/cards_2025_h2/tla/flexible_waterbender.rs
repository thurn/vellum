// Generated from the card store by `just card header`: notes go below the end marker.
//! Flexible Waterbender {3}{U}
//! Creature — Human Warrior Ally, 2/5
//!
//! Vigilance
//! Waterbend {3}: This creature has base power and toughness 5/2 until end of turn. (While paying a
//! waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlexibleWaterbender
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::generic(3), &[CostPart::waterbend(3)])).effect(
            &modify(
                this(),
                &[Modification::SetBasePt(
                    &Amount::Fixed(5),
                    &Amount::Fixed(2),
                )],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
