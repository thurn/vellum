// Generated from the card store by `just card header`: notes go below the end marker.
//! Doubtless One {3}{W}
//! Creature — Cleric Avatar, */*
//!
//! Doubtless One's power and toughness are each equal to the number of Clerics on the battlefield.
//! Whenever this creature deals damage, you gain that much life.
// End of the generated card header.
// Provisional (unread 20f8d233362c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoubtlessOne
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Cleric))),
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Cleric))),
            )],
        }),
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .card();
