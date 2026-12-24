// Generated from the card store by `just card header`: notes go below the end marker.
//! Prowess of the Fair {1}{B}
//! Kindred Enchantment — Elf
//!
//! Whenever another nontoken Elf is put into your graveyard from the battlefield, you may create a
//! 1/1 green Elf Warrior creature token.
// End of the generated card header.
// Provisional (unread a110c2b842a1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Prowess of the Fair
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Not(&Filter::Token),
    ])),
)
.whose(Players::You);
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();

pub static CARD: CardDef = Printed::ProwessOfTheFair
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &create_tokens(you(), &ELF_WARRIOR, 1)))
    ])
    .card()
    .creating(&[&ELF_WARRIOR]);
