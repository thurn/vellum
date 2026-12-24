// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoic Grove-Guide {4}{B/G}
//! Creature — Elf Druid, 5/4
//!
//! {1}{B/G}, Exile this card from your graveyard: Create a 2/2 black and green Elf creature token.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 8a2012f1b7cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stoic Grove-Guide
static ELF: CardDef = Token::ElfToken.card();

pub static CARD: CardDef = Printed::StoicGroveGuide
    .abilities(&[Ability::activated(Cost::of(
        mana("{B/G}{1}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .effect(&create_tokens(you(), &ELF, 1))])
    .card()
    .creating(&[&ELF]);
