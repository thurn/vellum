// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunting Triad {3}{G}
//! Kindred Sorcery — Elf
//!
//! Create three 1/1 green Elf Warrior creature tokens.
//! Reinforce 3—{3}{G} ({3}{G}, Discard this card: Put three +1/+1 counters on target creature.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Hunting Triad
static ELF_WARRIOR: CardDef = Token::ElfWarriorTokenG.card();

pub static CARD: CardDef = Printed::HuntingTriad
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &ELF_WARRIOR, 3)),
        Ability::reinforce(3, mana("{3}{G}")),
    ])
    .card()
    .creating(&[&ELF_WARRIOR]);
