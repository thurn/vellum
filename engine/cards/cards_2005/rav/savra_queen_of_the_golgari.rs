// Generated from the card store by `just card header`: notes go below the end marker.
//! Savra, Queen of the Golgari {2}{B}{G}
//! Legendary Creature — Elf Shaman, 2/2
//!
//! Whenever you sacrifice a black creature, you may pay 2 life. If you do, each other player
//! sacrifices a creature of their choice.
//! Whenever you sacrifice a green creature, you may gain 2 life.
// End of the generated card header.
// Provisional (unread 29538c9cad91, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::BLACK),
    ])),
);
const TRIGGER_1: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::GREEN),
    ])),
);

pub static CARD: CardDef = Printed::SavraQueenOfTheGolgari
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(2)])),
            if_then(
                if_you_do(),
                &sacrifice_chosen(
                    Players::EachOther(&Players::You),
                    Filter::Types(Types::CREATURE),
                    1,
                ),
            ),
        ])),
        Ability::triggered(&TRIGGER_1).effect(&may(you(), &gain_life(you(), 2))),
    ])
    .card();
