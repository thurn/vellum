// Generated from the card store by `just card header`: notes go below the end marker.
//! Morcant's Eyes {1}{G}
//! Kindred Enchantment — Elf
//!
//! At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put
//! it into your graveyard.)
//! {4}{G}{G}, Sacrifice this enchantment: Create X 2/2 black and green Elf creature tokens, where X
//! is the number of Elf cards in your graveyard. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread a89d671ce334, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Morcant's Eyes
static ELF: CardDef = Token::ElfToken.card();

pub static CARD: CardDef = Printed::MorcantsEyes
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 1)),
        Ability::activated(Cost::of(mana("{4}{G}{G}"), &[CostPart::SACRIFICE]))
            .as_a_sorcery()
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &ELF,
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Elf),
                )),
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&ELF]);
