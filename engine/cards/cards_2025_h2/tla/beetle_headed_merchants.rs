// Generated from the card store by `just card header`: notes go below the end marker.
//! Beetle-Headed Merchants {4}{B}
//! Creature — Human Citizen, 5/4
//!
//! Whenever this creature attacks, you may sacrifice another creature or artifact. If you do, draw
//! a card and put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRADE: Effect = sequence(&[
    may(
        you(),
        &sacrifice_another(
            you(),
            Filter::Types(Types::CREATURE.union(Types::ARTIFACT)),
        ),
    ),
    if_then(
        if_you_do(),
        &sequence(&[
            draw(you(), 1),
            add_counters(this(), CounterKind::PlusOne, 1),
        ]),
    ),
]);

pub static CARD: CardDef = Printed::BeetleHeadedMerchants
    .abilities(&[whenever_attacks(&TRADE)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
