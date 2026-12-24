// Generated from the card store by `just card header`: notes go below the end marker.
//! Stampeding Scurryfoot {G}
//! Creature — Mouse, 1/1
//!
//! Exhaust — {3}{G}: Put a +1/+1 counter on this creature. Create a 3/3 green Elephant creature
//! token. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stampeding Scurryfoot
static ELEPHANT: CardDef = Token::ElephantTokenG33.card();

pub static CARD: CardDef = Printed::StampedingScurryfoot
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .exhaust()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            create_tokens(you(), &ELEPHANT, 1),
        ]))])
    .card()
    .creating(&[&ELEPHANT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
