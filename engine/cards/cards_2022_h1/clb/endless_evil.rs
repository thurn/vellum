// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Evil {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! At the beginning of your upkeep, create a token that's a copy of enchanted creature, except the
//! token is 1/1.
//! When enchanted creature dies, if that creature was a Horror, return this card to its owner's
//! hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndlessEvil
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &create_copy_except(you(), Objects::AttachedTo, ExceptIx::new(0)),
        ),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .only_if(&Condition::Is(
            Objects::TriggeredOn,
            Filter::Subtype(Subtype::Horror),
        ))
        .effect(&return_to_hand(this_card_in_graveyard())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::The(ReferenceNoun::Token))])])
    .excepts(&[CopyException::ONE_ONE])
    .card();
