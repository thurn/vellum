// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystal Carapace {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3 and has ward {2}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread f3764e5802d8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystalCarapace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3), Modification::grant(0)],
        }),
        Ability::cycling(mana("{2}")),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{2}")))])
    .card();
