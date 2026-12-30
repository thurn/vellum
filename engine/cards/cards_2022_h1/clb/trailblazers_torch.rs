// Generated from the card store by `just card header`: notes go below the end marker.
//! Trailblazer's Torch {4}
//! Artifact — Equipment
//!
//! When this Equipment enters, you take the initiative.
//! Whenever equipped creature becomes blocked, it deals 2 damage to each creature blocking it.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EQUIPPED_BLOCKED: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::AttachedTo,
);

pub static CARD: CardDef = Printed::TrailblazersTorch
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&take_initiative(you())),
        Ability::triggered(&EQUIPPED_BLOCKED).effect(&damage_from(
            Objects::TriggeredOn,
            &Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Blocking, &Objects::TriggeredOn),
            ]))),
            Amount::Fixed(2),
        )),
        Ability::equip(mana("{1}")),
    ])
    .card()
    .creating(&[
        &crate::designations::THE_INITIATIVE,
        &crate::tclb::undercity::CARD,
    ]);
