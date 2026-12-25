// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolverine Riders {4}{G}{G}
//! Creature — Elf Warrior, 4/4
//!
//! At the beginning of each upkeep, create a 1/1 green Elf Warrior creature token.
//! Whenever another Elf you control enters, you gain life equal to its toughness.
// End of the generated card header.
// Provisional (unread c681945140d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wolverine Riders
static ELF_WARRIOR: CardDef = Token::ElfWarriorToken.card();
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WolverineRiders
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&create_tokens(you(), &ELF_WARRIOR, 1)),
        Ability::triggered(&TRIGGER_1).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::TriggeredOn),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&ELF_WARRIOR]);
