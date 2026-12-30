// Generated from the card store by `just card header`: notes go below the end marker.
//! Pre-War Formalwear {2}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, return target creature card with mana value 3 or less from your
//! graveyard to the battlefield and attach this Equipment to it.
//! Equipped creature gets +2/+2 and has vigilance.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PreWarFormalwear
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                attach(this(), those()),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
