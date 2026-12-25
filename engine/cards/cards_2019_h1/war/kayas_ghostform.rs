// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaya's Ghostform {B}
//! Enchantment — Aura
//!
//! Enchant creature or planeswalker you control
//! When enchanted permanent dies or is put into exile, return that card to the battlefield under
//! your control.
// End of the generated card header.
// Provisional (unread 84c9c46ff16c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KayasGhostform
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ]),
        ]))),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::DiesOrExiled,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&put_onto_battlefield(&onto_battlefield_under(
            that_card(),
            you(),
        ))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
