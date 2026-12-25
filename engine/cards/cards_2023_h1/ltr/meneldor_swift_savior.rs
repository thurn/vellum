// Generated from the card store by `just card header`: notes go below the end marker.
//! Meneldor, Swift Savior {3}{U}
//! Legendary Creature — Bird Soldier, 3/3
//!
//! Flying
//! Whenever Meneldor deals combat damage to a player, exile up to one target creature you own, then
//! return it to the battlefield under your control.
// End of the generated card header.
// Provisional (unread d21de5d5abdd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeneldorSwiftSavior
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Owned(&Players::You)]),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();
