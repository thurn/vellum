// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Lies of Loki {1}{U}
//! Creature — Illusion Villain, 1/3
//!
//! This creature gets +1/+0 for each other Illusion you control.
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread 18e370d2bf69, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LivingLiesOfLoki
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Illusion),
                    Filter::Whose(&Players::You),
                ])))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .card();
