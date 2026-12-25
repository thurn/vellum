// Generated from the card store by `just card header`: notes go below the end marker.
//! Snapdax, Apex of the Hunt {1}{R}{W}{B}
//! Legendary Creature — Dinosaur Cat Nightmare, 3/5
//!
//! Mutate {2}{B/R}{W}{W} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Double strike
//! Whenever this creature mutates, it deals 4 damage to target creature or planeswalker an opponent
//! controls and you gain 4 life.
// End of the generated card header.
// Provisional (unread 3ff271b98be0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnapdaxApexOfTheHunt
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES)
            .target(&TargetSpec::one(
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
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(4),
                },
                gain_life(you(), 4),
            ])),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::mutate(mana("{2}{B/R}{W}{W}"), 1)])
    .card();
