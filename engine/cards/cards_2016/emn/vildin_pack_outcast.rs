// Generated from the card store by `just card header`: notes go below the end marker.
//! Vildin-Pack Outcast {4}{R}
//! Creature — Werewolf Horror, 4/4
//!
//! Trample
//! {R}: This creature gets +1/-1 until end of turn.
//! {5}{R}{R}: Transform this creature.
//!
//! Dronepack Kindred
//! Creature — Eldrazi Werewolf, 5/7
//!
//! Trample
//! {1}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 05e9209dd6a0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VildinPackOutcast,
    PrintedShape::VildinPackOutcast,
    &[
        Printed::VildinPackOutcast
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
                    this(),
                    &[Modification::ModifyPt(1, -1)],
                    Duration::EndOfTurn,
                )),
                Ability::activated(Cost::mana(mana("{5}{R}{R}"))).effect(&transform(this())),
            ]),
        Printed::DronepackKindred
            .keywords(Keywords::TRAMPLE)
            .abilities(
                &[Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
                    this(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ))],
            ),
    ],
);
