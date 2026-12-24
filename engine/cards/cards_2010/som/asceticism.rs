// Generated from the card store by `just card header`: notes go below the end marker.
//! Asceticism {3}{G}{G}
//! Enchantment
//!
//! Creatures you control have hexproof.
//! {1}{G}: Regenerate target creature. (The next time it would be destroyed this turn, instead tap
//! it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (unread 3d6ad3f01008, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Asceticism
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .target(&TargetSpec::creature())
            .effect(&regenerate(target())),
    ])
    .card();
