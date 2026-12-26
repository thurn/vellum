// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander William Riker {1}{R}{W}
//! Legendary Creature — Human Officer, 3/3
//!
//! Vigilance, haste
//! {1}, {T}: You and target opponent each draw two cards.
// End of the generated card header.
// Provisional (unread 69c0a6ad3f76, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommanderWilliamRiker
    .keywords(Keywords::HASTE.union(Keywords::VIGILANCE))
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[draw(you(), 2), draw(target_player(), 2)]))],
    )
    .card();
