// Generated from the card store by `just card header`: notes go below the end marker.
//! Conclave Guildmage {G}{W}
//! Creature — Elf Cleric, 2/2
//!
//! {G}, {T}: Creatures you control gain trample until end of turn.
//! {5}{W}, {T}: Create a 2/2 green and white Elf Knight creature token with vigilance.
// End of the generated card header.
// Phase draft b4843e38347e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Conclave Guildmage
static ELF_KNIGHT: CardDef = Token::ElfKnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::ConclaveGuildmage
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{5}{W}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &ELF_KNIGHT,
            1,
        )),
    ])
    .card()
    .creating(&[&ELF_KNIGHT]);
