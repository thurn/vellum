// Generated from the card store by `just card header`: notes go below the end marker.
//! Hammerhand {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, target creature can't block this turn.
//! Enchanted creature gets +1/+1 and has haste.
// End of the generated card header.
// Provisional (unread 1ba56e346db9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hammerhand
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
    ])
    .card();
