// Generated from the card store by `just card header`: notes go below the end marker.
//! Pygmy Troll {1}{G}
//! Creature — Troll, 1/1
//!
//! Whenever this creature becomes blocked by a creature, this creature gets +1/+1 until end of
//! turn.
//! {G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 2087bbcb72ef, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PygmyTroll
    .abilities(&[
        Ability::triggered(&const { Trigger::becomes_blocked_by(&Filter::Types(Types::CREATURE)) })
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this())),
    ])
    .card();
