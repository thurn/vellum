// Generated from the card store by `just card header`: notes go below the end marker.
//! Weirding Wood {2}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice
//! this token: Draw a card.")
//! Enchanted land has "{T}: Add two mana of any one color."
// End of the generated card header.
// Provisional (unread 3c562b781592, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::WeirdingWood
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&investigate()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(2))])
    .card()
    .creating(&[&crate::tokens::CLUE]);
