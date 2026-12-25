// Generated from the card store by `just card header`: notes go below the end marker.
//! Thranduil the Strategist {3}{G}{U}
//! Legendary Creature — Elf Noble, 4/4
//!
//! Other Elves you control have "{T}: Add {G} or {U}."
//! Landfall — Whenever a land you control enters, create a 1/1 green Elf creature token.
// End of the generated card header.
// Provisional (unread 31bfc3a03b0b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thranduil the Strategist
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static ELF: CardDef = Token::ElfToken.card();

pub static CARD: CardDef = Printed::ThranduilTheStrategist
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elf),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&create_tokens(you(), &ELF, 1)),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet {
        colors: 0b01_0010,
        amount: 1,
    })])
    .card()
    .creating(&[&ELF]);
