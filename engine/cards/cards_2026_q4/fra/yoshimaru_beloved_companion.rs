// Generated from the card store by `just card header`: notes go below the end marker.
//! Yoshimaru, Beloved Companion {2}{W}
//! Legendary Creature — Dog, 2/2
//!
//! If one or more +1/+1 counters would be put on a creature you control, that many plus one +1/+1
//! counters are put on it instead.
//! {6}: Put a +1/+1 counter on target legendary creature.
// End of the generated card header.
// Provisional (unread 6055294f42fb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YoshimaruBelovedCompanion
    .abilities(&[
        Ability::replacing(&Replacement::counters_put(
            &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        )),
        Ability::activated(Cost::mana(mana("{6}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
