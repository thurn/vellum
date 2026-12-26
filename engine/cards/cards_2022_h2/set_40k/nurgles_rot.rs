// Generated from the card store by `just card header`: notes go below the end marker.
//! Nurgle's Rot {B}
//! Enchantment — Aura
//!
//! Enchant creature an opponent controls
//! When enchanted creature dies, return this card to its owner's hand and you create a 1/3 black
//! Demon creature token named Plaguebearer of Nurgle.
// End of the generated card header.
// Provisional (unread 30e6efc9cc3c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nurgle's Rot
static PLAGUEBEARER_OF_NURGLE: CardDef = Token::PlaguebearerOfNurgle.card();

pub static CARD: CardDef = Printed::NurglesRot
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            return_to_hand(this()),
            create_tokens(you(), &PLAGUEBEARER_OF_NURGLE, 1),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .says_you_at(&[1])
        .joined(&[Join::And])
        .refers(&[(2, Reference::It)])])
    .card()
    .creating(&[&PLAGUEBEARER_OF_NURGLE]);
