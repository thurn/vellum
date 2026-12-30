// Generated from the card store by `just card header`: notes go below the end marker.
//! Gemcutter Buccaneer {3}{R}
//! Creature — Orc Pirate Artificer, 1/3
//!
//! Whenever this creature or another Pirate you control enters, create a tapped Treasure token.
//! Treasures you control are Equipment in addition to their other types and have "Equipped creature
//! gets +2/+0," equip Pirate {1}, and equip {3}.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "Whenever this creature or another Pirate you control enters".
const PIRATE_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Pirate),
        Filter::Whose(&Players::You),
    ])),
);

/// Equip Pirate's target.
static PIRATE_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Subtype(Subtype::Pirate),
    ]),
)];

pub static CARD: CardDef = Printed::GemcutterBuccaneer
    .abilities(&[
        Ability::triggered(&PIRATE_ENTERS).effect(&create_tapped_tokens(you(), &TREASURE, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Treasure),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Equipment),
                Modification::grant(0),
                Modification::grant(1),
                Modification::grant(2),
            ],
        }),
    ])
    .grants(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::equip_quality(&PIRATE_YOU_CONTROL, mana("{1}")),
        Ability::equip(mana("{3}")),
    ])
    .card()
    .creating(&[&TREASURE]);
