// Generated from the card store by `just card header`: notes go below the end marker.
//! Rocketeer Boostbuggy {R}{G}
//! Artifact — Vehicle, 3/2
//!
//! Whenever this Vehicle attacks, create a Treasure token. (It's an artifact with "{T}, Sacrifice
//! this token: Add one mana of any color.")
//! Exhaust — {3}: This Vehicle becomes an artifact creature. Put a +1/+1 counter on it. (Activate
//! each exhaust ability only once.)
//! Crew 1
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RocketeerBoostbuggy
    .abilities(&[
        whenever_attacks(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::mana(mana("{3}")))
            .exhaust()
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::AddTypes(
                        Types::ARTIFACT.union(Types::CREATURE),
                    )],
                    Duration::Indefinite,
                ),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
        Ability::crew(1),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
