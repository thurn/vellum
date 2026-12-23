// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Villagers {3}{W}
//! Creature — Human Citizen, 3/3
//!
//! Whenever this creature attacks, choose target creature an opponent controls. Tap it, then you
//! may sacrifice an artifact or creature. If you do, put a stun counter on the chosen creature. (If
//! a permanent with a stun counter would become untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulVillagers
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            Effect::Tap(target()),
            may(
                you(),
                &sacrifice_chosen(
                    you(),
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    1,
                ),
            ),
            if_then(if_you_do(), &add_counters(target(), CounterKind::Stun, 1)),
        ]))])
    .card();
