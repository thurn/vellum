// Generated from the card store by `just card header`: notes go below the end marker.
//! Murder Investigation {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When enchanted creature dies, create X 1/1 white Soldier creature tokens, where X is its power.
// End of the generated card header.
// Provisional (unread 24aa85165fb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Murder Investigation
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::MurderInvestigation
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .where_x()
        .effect(&create_tokens_arriving(
            you(),
            &SOLDIER,
            Amount::Power(Objects::TriggeredOn),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&SOLDIER]);
