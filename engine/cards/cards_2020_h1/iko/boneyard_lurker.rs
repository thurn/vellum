// Generated from the card store by `just card header`: notes go below the end marker.
//! Boneyard Lurker {2}{B}{G}
//! Creature — Nightmare Beast, 4/4
//!
//! Mutate {2}{B/G}{B/G} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Whenever this creature mutates, return target permanent card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread ce4e6ec098fb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneyardLurker
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{2}{B/G}{B/G}"), 1)])
    .card();
