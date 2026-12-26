// Generated from the card store by `just card header`: notes go below the end marker.
//! Flickering Ward {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! As this Aura enters, choose a color.
//! Enchanted creature has protection from the chosen color. This effect doesn't remove this Aura.
//! {W}: Return this Aura to its owner's hand.
// End of the generated card header.
// Provisional (unread 13c04145608f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlickeringWard
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Sparing(
                &Protection::ChosenColor,
                SparedAuras::This,
            ))],
        }),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(3).refers(&[(1, Reference::It)])])
    .card();
