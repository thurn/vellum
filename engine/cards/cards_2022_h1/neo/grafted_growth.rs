// Generated from the card store by `just card header`: notes go below the end marker.
//! Grafted Growth {2}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, put a +1/+1 counter on target creature or Vehicle you control.
//! Enchanted land has "{T}: Add two mana of any one color."
// End of the generated card header.
// Provisional (unread 70953bd8405b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraftedGrowth
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(2))])
    .card();
