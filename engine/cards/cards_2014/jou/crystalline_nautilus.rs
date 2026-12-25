// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystalline Nautilus {2}{U}
//! Enchantment Creature — Nautilus, 4/4
//!
//! Bestow {3}{U}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! When this permanent becomes the target of a spell or ability, sacrifice it.
//! Enchanted creature gets +4/+4 and has "When this creature becomes the target of a spell or
//! ability, sacrifice it."
// End of the generated card header.
// Provisional (unread 44b374977a56, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::CrystallineNautilus
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 4), Modification::grant(0)],
        }),
    ])
    .casting(&[CastingOption::Bestow(mana("{3}{U}{U}"))])
    .grants(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&sacrifice(this())),
    ]);

pub static CARD: CardDef = card(Card::CrystallineNautilus, &[FACE, FACE.bestowed()]);
