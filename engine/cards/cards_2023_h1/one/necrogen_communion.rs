// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrogen Communion {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! Enchanted creature has toxic 2. (Players dealt combat damage by it also get two poison
//! counters.)
//! When enchanted creature dies, return that card to the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecrogenCommunion
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&put_onto_battlefield(&onto_battlefield_under(
            Objects::TriggeredOnIn(Zone::Graveyard),
            you(),
        ))),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .grants(&[Ability::toxic(2)])
    .card();
