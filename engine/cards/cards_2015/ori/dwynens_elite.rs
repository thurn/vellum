// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwynen's Elite {1}{G}
//! Creature — Elf Warrior, 2/2
//!
//! When this creature enters, if you control another Elf, create a 1/1 green Elf Warrior creature
//! token.
// End of the generated card header.
// Phase draft 9855d4e102ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Dwynen's Elite
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::DwynensElite
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Elf),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&create_tokens(you(), &ELF_WARRIOR, 1))])
    .card()
    .creating(&[&ELF_WARRIOR]);
