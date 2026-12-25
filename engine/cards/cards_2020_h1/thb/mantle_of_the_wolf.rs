// Generated from the card store by `just card header`: notes go below the end marker.
//! Mantle of the Wolf {3}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +4/+4.
//! When this Aura is put into a graveyard from the battlefield, create two 2/2 green Wolf creature
//! tokens.
// End of the generated card header.
// Provisional (unread b945d3eb41f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mantle of the Wolf
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::MantleOfTheWolf
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 4)],
        }),
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &WOLF, 2)),
    ])
    .card()
    .creating(&[&WOLF]);
