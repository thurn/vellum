// Generated from the card store by `just card header`: notes go below the end marker.
//! Dauntless Bodyguard {W}
//! Creature — Human Knight, 2/1
//!
//! As this creature enters, choose another creature you control.
//! Sacrifice this creature: The chosen creature gains indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DauntlessBodyguard
    .abilities(&[
        Ability::replacing(&Replacement::choose_permanent_as_enters(
            &creature_you_control(),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            Objects::ChosenPermanent,
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
