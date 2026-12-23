// Generated from the card store by `just card header`: notes go below the end marker.
//! Atomic Microsizer {U}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0.
//! Whenever equipped creature attacks, choose up to one target creature. That creature can't be
//! blocked this turn and has base power and toughness 1/1 until end of turn.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::AtomicMicrosizer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BeBlocked(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::SetBasePt(
                        &Amount::Fixed(1),
                        &Amount::Fixed(1),
                    )],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::equip(mana("{2}")),
    ])
    .card();
