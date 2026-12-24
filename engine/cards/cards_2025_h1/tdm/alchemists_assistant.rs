// Generated from the card store by `just card header`: notes go below the end marker.
//! Alchemist's Assistant {1}{B}
//! Creature — Monkey, 2/1
//!
//! Lifelink
//! Renew — {1}{B}, Exile this card from your graveyard: Put a lifelink counter on target creature.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlchemistsAssistant
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::Lifelink, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Renew")])
    .card();
