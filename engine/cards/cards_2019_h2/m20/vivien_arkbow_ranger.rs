// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien, Arkbow Ranger {1}{G}{G}{G}
//! Legendary Planeswalker — Vivien, loyalty 4
//!
//! +1: Distribute two +1/+1 counters among up to two target creatures. They gain trample until end
//! of turn.
//! −3: Target creature you control deals damage equal to its power to target creature or
//! planeswalker.
//! −5: You may reveal a creature card you own from outside the game and put it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VivienArkbowRanger
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::creature().range(0, 2))
            .effect(&sequence(&[
                distribute_counters(CounterKind::PlusOne, 2),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(-3))
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                ),
            ])
            .effect(&damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            )),
        Ability::activated(Cost::loyalty(-5)).effect(&wish(creature())),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();
