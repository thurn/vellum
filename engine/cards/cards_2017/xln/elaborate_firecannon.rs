// Generated from the card store by `just card header`: notes go below the end marker.
//! Elaborate Firecannon {2}
//! Artifact
//!
//! This artifact doesn't untap during your untap step.
//! {4}, {T}: This artifact deals 2 damage to any target.
//! At the beginning of your upkeep, you may discard a card. If you do, untap this artifact.
// End of the generated card header.
// Provisional (unread a4d5ee1b9bbe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElaborateFirecannon
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &Effect::Untap(this())),
        ])),
    ])
    .card();
