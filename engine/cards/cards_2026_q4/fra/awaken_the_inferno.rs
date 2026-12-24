// Generated from the card store by `just card header`: notes go below the end marker.
//! Awaken the Inferno {4}{R}
//! Sorcery
//!
//! Awaken the Inferno deals 6 damage to target creature or planeswalker an opponent controls. Put a
//! +1/+1 counter on up to one target creature you control.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Phase draft 015ff8d34fe5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AwakenTheInferno
    .abilities(&[
        Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::PLANESWALKER),
                            Filter::Whose(&Players::EachOpponent),
                        ]),
                    ]),
                ),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
            ])
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(6),
                },
                add_counters(nth_target(1), CounterKind::PlusOne, 1),
            ])),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
