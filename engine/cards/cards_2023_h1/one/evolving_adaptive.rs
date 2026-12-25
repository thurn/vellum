// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolving Adaptive {G}
//! Creature — Phyrexian Warrior, 0/0
//!
//! This creature enters with an oil counter on it.
//! This creature gets +1/+1 for each oil counter on it.
//! Whenever another creature you control enters, if that creature has greater power or toughness
//! than this creature, put an oil counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Another creature you control enters".
const ANOTHER_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

/// "That creature has greater power or toughness than this creature."
const GREATER: Condition = Condition::Any(&[
    Condition::Compare(
        Amount::Power(Objects::TriggeredOn),
        Comparison::MoreThan,
        Amount::Power(Objects::This),
    ),
    Condition::Compare(
        Amount::Toughness(Objects::TriggeredOn),
        Comparison::MoreThan,
        Amount::Toughness(Objects::This),
    ),
]);

pub static CARD: CardDef = Printed::EvolvingAdaptive
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(1),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Oil),
                &Amount::Counters(Objects::This, CounterKind::Oil),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&ANOTHER_ENTERS)
            .only_if(&GREATER)
            .effect(&add_counters(this(), CounterKind::Oil, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
