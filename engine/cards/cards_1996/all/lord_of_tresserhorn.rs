// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord of Tresserhorn {1}{U}{B}{R}
//! Legendary Creature — Zombie, 10/4
//!
//! When Lord of Tresserhorn enters, you lose 2 life, you sacrifice two creatures, and target
//! opponent draws two cards.
//! {B}: Regenerate Lord of Tresserhorn.
// End of the generated card header.
// Provisional (unread c32ffe4ca316, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LordOfTresserhorn
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(you(), 2),
                sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 2),
                draw(target_player(), 2),
            ])),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this())),
    ])
    .wordings(&[Wording::of(0)
        .says_you()
        .joined(&[Join::And, Join::And, Join::And])])
    .card();
