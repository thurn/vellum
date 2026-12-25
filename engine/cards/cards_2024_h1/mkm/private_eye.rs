// Generated from the card store by `just card header`: notes go below the end marker.
//! Private Eye {1}{W}{U}
//! Creature — Homunculus Detective, 3/3
//!
//! Other Detectives you control get +1/+1.
//! Whenever you draw your second card each turn, target Detective can't be blocked this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrivateEye
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Detective),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Detective),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
