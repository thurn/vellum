// Generated from the card store by `just card header`: notes go below the end marker.
//! Necropanther {1}{W}{B}
//! Creature — Cat Nightmare, 3/3
//!
//! Mutate {2}{W/B}{W/B} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Whenever this creature mutates, return target creature card with mana value 3 or less from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 2d5d89a03efb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necropanther
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{2}{W/B}{W/B}"), 1)])
    .card();
