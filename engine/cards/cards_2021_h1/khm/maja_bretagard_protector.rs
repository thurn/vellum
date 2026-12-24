// Generated from the card store by `just card header`: notes go below the end marker.
//! Maja, Bretagard Protector {2}{G}{W}{W}
//! Legendary Creature — Human Warrior, 2/3
//!
//! Other creatures you control get +1/+1.
//! Landfall — Whenever a land you control enters, create a 1/1 white Human Warrior creature token.
// End of the generated card header.
// Phase draft f0a7f9176ec0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Maja, Bretagard Protector
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static HUMAN_WARRIOR: CardDef = Token::HumanWarriorToken.card();

pub static CARD: CardDef = Printed::MajaBretagardProtector
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&create_tokens(you(), &HUMAN_WARRIOR, 1)),
    ])
    .card()
    .creating(&[&HUMAN_WARRIOR]);
