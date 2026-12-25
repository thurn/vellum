// Generated from the card store by `just card header`: notes go below the end marker.
//! Dirge Bat {2}{B}{B}
//! Creature — Bat, 3/3
//!
//! Mutate {4}{B}{B} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Flash
//! Flying
//! Whenever this creature mutates, destroy target creature or planeswalker an opponent controls.
// End of the generated card header.
// Provisional (unread 1500d17105d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DirgeBat
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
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
            .effect(&destroy(target())),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{4}{B}{B}"), 1)])
    .card();
