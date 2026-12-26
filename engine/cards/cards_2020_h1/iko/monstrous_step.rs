// Generated from the card store by `just card header`: notes go below the end marker.
//! Monstrous Step {4}{G}
//! Sorcery
//!
//! Target creature gets +7/+7 until end of turn. Up to one other target creature blocks it this
//! turn if able.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonstrousStep
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::creature(),
                TargetSpec::up_to_one(TargetKind::Permanent, creature()).distinct(),
            ])
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(7, 7)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::BlocksIfAble {
                            blockers: nth_target(1),
                            attackers: target(),
                        },
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::cycling(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
