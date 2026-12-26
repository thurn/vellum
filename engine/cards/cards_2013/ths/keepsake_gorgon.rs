// Generated from the card store by `just card header`: notes go below the end marker.
//! Keepsake Gorgon {3}{B}{B}
//! Creature — Gorgon, 2/5
//!
//! Deathtouch
//! {5}{B}{B}: Monstrosity 1. (If this creature isn't monstrous, put a +1/+1 counter on it and it
//! becomes monstrous.)
//! When this creature becomes monstrous, destroy target non-Gorgon creature an opponent controls.
// End of the generated card header.
// Provisional (unread c511e08bb97d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeepsakeGorgon
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{5}{B}{B}"))).effect(&monstrosity(1)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Gorgon)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
