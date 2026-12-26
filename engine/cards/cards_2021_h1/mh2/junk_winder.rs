// Generated from the card store by `just card header`: notes go below the end marker.
//! Junk Winder {5}{U}{U}
//! Creature — Serpent, 5/6
//!
//! Affinity for tokens (This spell costs {1} less to cast for each token you control.)
//! Whenever a token you control enters, tap target nonland permanent an opponent controls. It
//! doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// Affinity for tokens: this spell costs {1} less to cast for each token you control.
static AFFINITY_FOR_TOKENS: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[Filter::Token, Filter::Whose(&Players::You)]),
    }));

const TOKEN_YOU_CONTROL_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[Filter::Token, Filter::Whose(&Players::You)])),
);

static TAP_AND_FREEZE: Effect = sequence(&[Effect::Tap(target()), skip_next_untap(target())]);

pub static CARD: CardDef = Printed::JunkWinder
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_TOKENS),
        Ability::triggered(&TOKEN_YOU_CONTROL_ENTERS)
            .target(&TargetSpec::permanent(Filter::All(&[
                nonland(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&TAP_AND_FREEZE),
    ])
    .card();
