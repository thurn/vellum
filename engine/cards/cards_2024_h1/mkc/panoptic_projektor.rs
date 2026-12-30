// Generated from the card store by `just card header`: notes go below the end marker.
//! Panoptic Projektor {4}
//! Artifact
//!
//! {T}: The next face-down creature spell you cast this turn costs {3} less to cast.
//! If turning a face-down permanent face up causes a triggered ability of a permanent you control
//! to trigger, that ability triggers an additional time.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PanopticProjektor
    .abilities(&[
        Ability::activated(Cost::part(&CostPart::TAP)).effect(&change_rule(
            &RuleChange::spell_costs(
                Players::You,
                Filter::All(&[Filter::FaceDown, creature()]),
                SpellCost::NextLessBy(&Amount::Fixed(3)),
            ),
            Duration::EndOfTurn,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TriggersAgain {
                sources: TriggerSources::Permanents(yours()),
                cause: TriggerCause::TurningFaceUp,
                spells: false,
                another: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();
