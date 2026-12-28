// Generated from the card store by `just card header`: notes go below the end marker.
//! Whiplash, Vengeful Engineer {B}
//! Legendary Creature — Human Artificer Villain, 2/2
//!
//! Whiplash enters tapped.
//! Whenever Whiplash attacks, if he's equipped, each opponent loses X life and you gain X life,
//! where X is the number of Equipment attached to him.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of Equipment attached to him."
const ATTACHED: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Equipment),
    Filter::AttachedTo(&Objects::This),
])));

pub static CARD: CardDef = Printed::WhiplashVengefulEngineer
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .only_if(&Condition::Is(Objects::This, Filter::Equipped))
            .effect(&sequence(&[
                Effect::LoseLife {
                    player: each_opponent(),
                    amount: ATTACHED,
                },
                Effect::GainLife {
                    player: you(),
                    amount: ATTACHED,
                },
            ])),
    ])
    .card();
