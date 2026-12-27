// Generated from the card store by `just card header`: notes go below the end marker.
//! Judge Unworthy {1}{W}
//! Instant
//!
//! Choose target attacking or blocking creature. Scry 3, then reveal the top card of your library.
//! Judge Unworthy deals damage equal to that card's mana value to that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIGHTING: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
]));

pub static CARD: CardDef = Printed::JudgeUnworthy
    .abilities(&[Ability::spell().target(&FIGHTING).effect(&sequence(&[
        scry(you(), 3),
        reveal(top_of_library(&Players::You, 1)),
        Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::ManaValue(top_of_library(&Players::You, 1)),
        },
    ]))])
    .card();
