// Generated from the card store by `just card header`: notes go below the end marker.
//! Leaf-Crowned Visionary {G}{G}
//! Creature — Elf Druid, 1/1
//!
//! Other Elves you control get +1/+1.
//! Whenever you cast an Elf spell, you may pay {G}. If you do, draw a card.
// End of the generated card header.
// Provisional (unread d8664d0c60ba, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeafCrownedVisionary
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elf),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Subtype(Subtype::Elf))).effect(
            &sequence(&[
                may_pay(you(), mana("{G}")),
                if_then(if_you_do(), &draw(you(), 1)),
            ]),
        ),
    ])
    .card();
