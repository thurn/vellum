// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhys the Redeemed {G/W}
//! Legendary Creature — Elf Warrior, 1/1
//!
//! {2}{G/W}, {T}: Create a 1/1 green and white Elf Warrior creature token.
//! {4}{G/W}{G/W}, {T}: For each creature token you control, create a token that's a copy of that
//! creature.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

const TOKENS: Objects = permanents(Filter::All(&[creature(), Filter::Token, yours()]));

pub static CARD: CardDef =
    Printed::RhysTheRedeemed
        .abilities(&[
            Ability::activated(Cost::of(mana("{2}{G/W}"), &[CostPart::TAP]))
                .effect(&create_tokens(you(), &ELF_WARRIOR, 1)),
            Ability::activated(Cost::of(mana("{4}{G/W}{G/W}"), &[CostPart::TAP]))
                .effect(&create_copy(you(), TOKENS)),
        ])
        .card()
        .creating(&[&ELF_WARRIOR]);
