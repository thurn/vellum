// Generated from the card store by `just card header`: notes go below the end marker.
//! Deepchannel Duelist {W}{U}
//! Creature — Merfolk Soldier, 2/2
//!
//! At the beginning of your end step, untap target Merfolk you control.
//! Other Merfolk you control get +1/+1.
// End of the generated card header.
// Provisional (unread 2350fdff640e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepchannelDuelist
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&Effect::Untap(target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Merfolk),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
