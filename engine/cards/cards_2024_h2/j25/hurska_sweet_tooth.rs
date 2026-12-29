// Generated from the card store by `just card header`: notes go below the end marker.
//! Hurska Sweet-Tooth {2}{G}
//! Legendary Creature — Bear, 3/3
//!
//! Whenever Hurska attacks, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this
//! token: You gain 3 life.")
//! Whenever you gain life, you may pay {G/W}. When you do, target creature gets +X/+X until end of
//! turn, where X is the amount of life you gained.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::HurskaSweetTooth
    .abilities(&[
        whenever_attacks(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&sequence(&[
            may_pay(you(), mana("{G/W}")),
            reflexive_carrying(Condition::Did, 2, &Amount::Carried),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(&Amount::Carried, &Amount::Carried)],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&FOOD]);
