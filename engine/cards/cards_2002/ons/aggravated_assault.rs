// Generated from the card store by `just card header`: notes go below the end marker.
//! Aggravated Assault {2}{R}
//! Enchantment
//!
//! {3}{R}{R}: Untap all creatures you control. After this main phase, there is an additional combat
//! phase followed by an additional main phase. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AggravatedAssault
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{R}{R}")))
        .as_a_sorcery()
        .effect(&sequence(&[
            Effect::Untap(permanents(creature_you_control())),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Combat, TurnPhase::Main],
                only: None,
            }),
        ]))])
    .card();
