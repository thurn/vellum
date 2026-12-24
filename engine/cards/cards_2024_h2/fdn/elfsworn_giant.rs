// Generated from the card store by `just card header`: notes go below the end marker.
//! Elfsworn Giant {3}{G}{G}
//! Creature — Giant, 5/3
//!
//! Reach (This creature can block creatures with flying.)
//! Landfall — Whenever a land you control enters, create a 1/1 green Elf Warrior creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::ElfswornGiant
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&create_tokens(you(), &ELF_WARRIOR, 1))])
    .card()
    .creating(&[&ELF_WARRIOR]);
