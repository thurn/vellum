// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror Mockery {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature attacks, you may create a token that's a copy of that creature.
//! Exile that token at end of combat.
// End of the generated card header.
// Provisional (unread e7b4627bffd2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorMockery
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            may(you(), &create_copy(you(), Objects::AttachedTo)),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::That(ReferenceNoun::Token)),
    ])])
    .card();
