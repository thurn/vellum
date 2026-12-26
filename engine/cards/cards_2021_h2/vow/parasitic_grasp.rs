// Generated from the card store by `just card header`: notes go below the end marker.
//! Parasitic Grasp {1}{B}
//! Instant
//!
//! Cleave {1}{B}{B} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Parasitic Grasp deals 3 damage to target [Human] creature. You gain 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAIN: Effect = sequence(&[
    Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(3),
    },
    gain_life(you(), 3),
]);

pub static CARD: CardDef = Printed::ParasiticGrasp
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Human),
                creature(),
            ])))
            .effect(&DRAIN),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&DRAIN),
    ])
    .casting(&[CastingOption::cleave(mana("{1}{B}{B}"), 1)])
    .card();
