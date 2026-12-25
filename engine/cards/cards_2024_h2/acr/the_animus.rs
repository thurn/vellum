// Generated from the card store by `just card header`: notes go below the end marker.
//! The Animus {2}
//! Legendary Artifact
//!
//! At the beginning of your end step, exile up to one target legendary creature card from a
//! graveyard with a memory counter on it.
//! {T}: Until your next turn, target legendary creature you control becomes a copy of target
//! creature card in exile with a memory counter on it. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheAnimus
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                add_counters(those(), CounterKind::Memory, 1),
            ])),
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ])),
                TargetSpec::exiled_card(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::Memory),
                ])),
            ])
            .effect(&become_copy(
                target(),
                nth_target(1),
                Duration::UntilYourNextTurn,
            )),
    ])
    .card();
