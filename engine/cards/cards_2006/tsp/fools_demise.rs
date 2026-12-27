// Generated from the card store by `just card header`: notes go below the end marker.
//! Fool's Demise {4}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, return that card to the battlefield under your control.
//! When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoolsDemise
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&put_onto_battlefield(&onto_battlefield_under(
            that_card(),
            you(),
        ))),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))]),
        Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)]),
    ])
    .card();
