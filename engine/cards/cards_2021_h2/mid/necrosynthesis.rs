// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrosynthesis {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever another creature dies, put a +1/+1 counter on this creature."
//! When enchanted creature dies, look at the top X cards of your library, where X is its power. Put
//! one of those cards into your hand and the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necrosynthesis
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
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
        .where_x()
        .effect(&dig_looking(
            you(),
            Amount::Power(Objects::TriggeredOn),
            taken_into_hand(1),
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Card)),
    ])])
    .grants(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
