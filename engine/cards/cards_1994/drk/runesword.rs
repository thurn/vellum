// Generated from the card store by `just card header`: notes go below the end marker.
//! Runesword {6}
//! Artifact
//!
//! {3}, {T}: Target attacking creature gets +2/+0 until end of turn. When that creature leaves the
//! battlefield this turn, sacrifice this artifact. If the creature deals damage to a creature this
//! turn, the creature dealt damage can't be regenerated this turn. If a creature dealt damage by
//! the targeted creature would die this turn, exile that creature instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::Runesword
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Attacking, creature()]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
                change_rule(
                    &RuleChange::DAMAGED_BY_TARGET_CANT_REGENERATE,
                    Duration::EndOfTurn,
                ),
                replace_until(&Replacement::DIES_DAMAGED_BY_TARGET, Duration::EndOfTurn),
            ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Leaves,
                Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&sacrifice(this())),
    ])
    .card();
