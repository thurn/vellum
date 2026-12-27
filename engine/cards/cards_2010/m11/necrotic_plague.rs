// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrotic Plague {2}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "At the beginning of your upkeep, sacrifice this creature."
//! When enchanted creature dies, its controller chooses target creature one of their opponents
//! controls. Return this card from its owner's graveyard to the battlefield attached to that
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::NecroticPlague
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&const { Trigger::of(TriggerEvent::Dies, Subject::AttachedTo) })
            .target(&TargetSpec::creature_chosen_by_that_player())
            .effect(&put_onto_attached(
                &onto_battlefield_under(this_card_in_graveyard(), you()),
                &Filter::OneOf(&target()),
            )),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice(this())),
    ])
    .card();
