// Generated from the card store by `just card header`: notes go below the end marker.
//! Electric Eel {U}
//! Creature — Fish, 1/1
//!
//! When this creature enters, it deals 1 damage to you.
//! {R}{R}: This creature gets +2/+0 until end of turn and deals 1 damage to you.
// End of the generated card header.
// Provisional (unread e8031f80cf4f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElectricEel
    .abilities(&[
        when_enters(&deal_damage_to(you(), 1)),
        Ability::activated(Cost::mana(mana("{R}{R}")))
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
                deal_damage_to(you(), 1),
            ])),
    ])
    .card();
