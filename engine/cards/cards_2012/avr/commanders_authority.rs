// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander's Authority {4}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "At the beginning of your upkeep, create a 1/1 white Human creature
//! token."
// End of the generated card header.
// Provisional (unread 210c1568f8c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Commander's Authority
static HUMAN: CardDef = Token::HumanTokenW.card();

pub static CARD: CardDef =
    Printed::CommandersAuthority
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::grant(0)],
            }),
        ])
        .grants(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&create_tokens(you(), &HUMAN, 1)),
        ])
        .card()
        .creating(&[&HUMAN]);
