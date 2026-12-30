// Generated from the card store by `just card header`: notes go below the end marker.
//! Rhystic Cave
//! Land
//!
//! {T}: Choose a color. Add one mana of that color unless any player pays {1}. Activate only as an
//! instant.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNLESS_PAID: Effect = unless_any(
    &add_mana(you(), ManaSet::any_color(1)),
    Players::EachPlayer,
    Cost::mana(mana("{1}")),
);

pub static CARD: CardDef = Printed::RhysticCave
    .abilities(&[Ability::mana_then(Cost::TAP, &UNLESS_PAID).as_an_instant()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CAVE: &str = Card::RhysticCave;

    pub const SCENARIOS: &[Scenario] = &[
        // Nobody can pay {1}, so nobody is asked to.
        Scenario::new("Rhystic Cave taps for a mana of the chosen color where nobody can pay")
            .battlefield(P0, &[CAVE])
            .actions(&[
                ME.activates(CAVE, 0),
                ME.chooses_color(Colors::RED),
                stack(0),
                ME.mana(ManaColor::Red, 1),
                ME.tapped(CAVE, 1),
            ]),
    ];
}
