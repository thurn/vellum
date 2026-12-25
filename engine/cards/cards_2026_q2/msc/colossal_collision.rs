// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Collision {3}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control. Then that creature deals damage equal to its
//! power to target creature an opponent controls.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 3aa8e5d7d8ab, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossalCollision
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ),
            ])
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                damage_from(
                    nth_target(0),
                    &Recipients::Permanents(nth_target(1)),
                    Amount::Power(nth_target(0)),
                ),
            ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen]).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
