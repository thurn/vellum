// Generated from the card store by `just card header`: notes go below the end marker.
//! Parnesse, the Subtle Brush {2}{U}{B}{R}
//! Legendary Creature — Vampire Wizard, 4/4
//!
//! Whenever you or a permanent you control becomes the target of a spell or ability an opponent
//! controls, counter that spell or ability unless that player pays 4 life.
//! Whenever you copy a spell, up to one target opponent may also copy that spell. They may choose
//! new targets for that copy.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::ParnesseTheSubtleBrush
    .abilities(&[
        Ability::triggered(
            &Trigger::YOU_BECOME_TARGET_OF_SPELL_OR_ABILITY
                .whose(Players::EachOpponent)
                .also(
                    &const {
                        Trigger::of(
                            TriggerEvent::BecomesTargetOfSpellOrAbility,
                            Subject::A(yours()),
                        )
                        .whose(Players::EachOpponent)
                    },
                ),
        )
        .effect(&unless(
            &counter(Objects::TriggeredOn),
            that_player(),
            Cost::part(&CostPart::Life(4)),
        )),
        Ability::triggered(&Trigger::copies(Players::You, Filter::Any))
            .target(&TargetSpec::up_to_one(
                TargetKind::Player,
                Filter::Whose(&Players::EachOpponent),
            ))
            .effect(&may(
                target_player(),
                &copy_spell_for(target_player(), Objects::TriggeredOn),
            )),
    ])
    .card();
