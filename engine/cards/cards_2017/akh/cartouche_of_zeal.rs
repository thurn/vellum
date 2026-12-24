// Generated from the card store by `just card header`: notes go below the end marker.
//! Cartouche of Zeal {R}
//! Enchantment — Aura Cartouche
//!
//! Enchant creature you control
//! When this Aura enters, target creature can't block this turn.
//! Enchanted creature gets +1/+1 and has haste. (It can attack and {T} no matter when it came under
//! your control.)
// End of the generated card header.
// Provisional (unread 0f6615101d10, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CartoucheOfZeal
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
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
