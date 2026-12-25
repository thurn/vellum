// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Tyrant {8}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying, trample
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! At the beginning of your upkeep, sacrifice this creature unless you pay {R}{R}{R}{R}.
//! {R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 6e7847d2ccee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::DragonTyrant
        .keywords(
            Keywords::DOUBLE_STRIKE
                .union(Keywords::FLYING)
                .union(Keywords::TRAMPLE),
        )
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                &unless_pays(&sacrifice(this()), you(), mana("{R}{R}{R}{R}")),
            ),
            Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
        ])
        .card();
