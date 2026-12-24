// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfkin Bond {4}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, create a 2/2 green Wolf creature token.
//! Enchanted creature gets +2/+2.
// End of the generated card header.
// Provisional (unread 38c2340b67f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wolfkin Bond
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::WolfkinBond
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&create_tokens(you(), &WOLF, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card()
    .creating(&[&WOLF]);
