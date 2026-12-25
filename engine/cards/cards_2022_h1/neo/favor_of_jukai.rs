// Generated from the card store by `just card header`: notes go below the end marker.
//! Favor of Jukai {3}{G}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! As long as enchanted permanent is a creature, it gets +3/+3 and has reach.
//! Channel — {1}{G}, Discard this card: Target creature gets +3/+3 and gains reach until end of
//! turn.
// End of the generated card header.
// Provisional (unread 2186d4a382ed, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FavorOfJukai
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Types(Types::CREATURE),
            )),
            modifications: &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::channel(mana("{1}{G}"))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::REACH),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
