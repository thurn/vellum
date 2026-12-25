// Generated from the card store by `just card header`: notes go below the end marker.
//! Valor of the Worthy {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! When enchanted creature leaves the battlefield, create a 1/1 white Spirit creature token with
//! flying.
// End of the generated card header.
// Provisional (unread 415f88cea1da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Valor of the Worthy
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ValorOfTheWorthy
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Leaves,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
