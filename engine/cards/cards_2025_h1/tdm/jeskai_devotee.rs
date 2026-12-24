// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeskai Devotee {1}{R}
//! Creature — Orc Monk, 2/2
//!
//! Flurry — Whenever you cast your second spell each turn, this creature gets +1/+1 until end of
//! turn.
//! {1}: Add {U}, {R}, or {W}. Activate only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskaiDevotee
    .abilities(&[
        Ability::triggered(&Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)))
            .effect(&modify(
                this(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::mana(
            Cost::mana(mana("{1}")),
            ManaSet {
                colors: 0b0_1011,
                amount: 1,
            },
        )
        .once_each_turn(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Flurry")])
    .card();
