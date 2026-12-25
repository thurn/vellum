// Generated from the card store by `just card header`: notes go below the end marker.
//! Pouncing Shoreshark {4}{U}
//! Creature — Shark Beast, 4/3
//!
//! Mutate {3}{U} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Flash
//! Whenever this creature mutates, you may return target creature an opponent controls to its
//! owner's hand.
// End of the generated card header.
// Provisional (unread 5e60131072f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PouncingShoreshark
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{3}{U}"), 1)])
    .card();
