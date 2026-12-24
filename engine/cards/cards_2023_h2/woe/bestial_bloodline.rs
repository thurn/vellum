// Generated from the card store by `just card header`: notes go below the end marker.
//! Bestial Bloodline {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2.
//! {4}{G}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread a270fe81db6e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BestialBloodline
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::activated(Cost::mana(mana("{4}{G}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
