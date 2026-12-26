// Generated from the card store by `just card header`: notes go below the end marker.
//! Cathar's Call {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has vigilance and "At the beginning of your end step, create a 1/1 white
//! Human creature token."
// End of the generated card header.
// Provisional (unread f45000e9bb87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cathar's Call
static HUMAN: CardDef = Token::HumanTokenW.card();

pub static CARD: CardDef = Printed::CatharsCall
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&create_tokens(
            you(),
            &HUMAN,
            1,
        )),
    ])
    .card()
    .creating(&[&HUMAN]);
