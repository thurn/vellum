// Generated from the card store by `just card header`: notes go below the end marker.
//! Trickster's Elk {2}{G}
//! Enchantment Creature — Elk, 3/3
//!
//! Bestow {1}{G} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Enchanted creature loses all abilities and is a green Elk creature with base power and toughness
//! 3/3.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ELK: LayerSpec = LayerSpec {
    affected: Objects::AttachedTo,
    condition: None,
    modifications: &[
        Modification::LoseAllAbilities,
        Modification::SetColors(Colors::GREEN),
        Modification::SetTypes(Types::CREATURE),
        Modification::SetSubtype(Subtype::Elk),
        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
    ],
};

const TRICKSTER: Face = Printed::TrickstersElk
    .casting(&[CastingOption::bestow(mana("{1}{G}"))])
    .abilities(&[Ability::static_ability(&ELK)]);

pub static CARD: CardDef = card(Card::TrickstersElk, &[TRICKSTER, TRICKSTER.bestowed()]);
