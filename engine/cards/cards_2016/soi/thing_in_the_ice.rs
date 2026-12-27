// Generated from the card store by `just card header`: notes go below the end marker.
//! Thing in the Ice {1}{U}
//! Creature — Horror, 0/4
//!
//! Defender
//! This creature enters with four ice counters on it.
//! Whenever you cast an instant or sorcery spell, remove an ice counter from this creature. Then if
//! it has no ice counters on it, transform it.
//!
//! Awoken Horror
//! Creature — Kraken Horror, 7/8
//!
//! When this creature transforms into Awoken Horror, return all non-Horror creatures to their
//! owners' hands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ThingInTheIce,
    PrintedShape::ThingInTheIce,
    &[
        Printed::ThingInTheIce
            .keywords(Keywords::DEFENDER)
            .abilities(&[
                Ability::replacing(&Replacement::enters_with_counters(
                    CounterKind::Ice,
                    &Amount::Fixed(4),
                )),
                Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                    &sequence(&[
                        remove_counters(this(), CounterKind::Ice, 1),
                        if_then(
                            Condition::Compare(
                                Amount::Counters(Objects::This, CounterKind::Ice),
                                Comparison::Equal,
                                Amount::Fixed(0),
                            ),
                            &transform(this()),
                        ),
                    ]),
                ),
            ])
            .wordings(&[
                Wording::of(0).refers(&[(1, Reference::It)]),
                Wording::of(1).joined(&[Join::StopThen]).refers(&[
                    (1, Reference::It),
                    (2, Reference::It),
                    (3, Reference::It),
                ]),
            ]),
        Printed::AwokenHorror
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .effect(&return_to_hand(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Horror)),
            ]))))])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])]),
    ],
);
