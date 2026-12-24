// Generated from the card store by `just card header`: notes go below the end marker.
//! Vineweft {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! {4}{G}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 9ed33c7f1d2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vineweft
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{4}{G}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
