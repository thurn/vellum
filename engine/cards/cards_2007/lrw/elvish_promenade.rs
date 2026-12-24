// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Promenade {3}{G}
//! Kindred Sorcery — Elf
//!
//! Create a 1/1 green Elf Warrior creature token for each Elf you control.
// End of the generated card header.
// Provisional (unread d0445ec840c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elvish Promenade
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::ElvishPromenade
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &ELF_WARRIOR,
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Elf),
            Filter::Whose(&Players::You),
        ]))),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&ELF_WARRIOR]);
