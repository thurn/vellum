// Generated from the card store by `just card header`: notes go below the end marker.
//! Carnage Gladiator {2}{B}{R}
//! Creature — Skeleton Warrior, 4/2
//!
//! Whenever a creature blocks, that creature's controller loses 1 life.
//! {1}{B}{R}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 44b355861ad8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarnageGladiator
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Blocks { what: None },
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&lose_life(Players::ControllerOf(Objects::TriggeredOn), 1)),
        Ability::activated(Cost::mana(mana("{1}{B}{R}"))).effect(&regenerate(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
