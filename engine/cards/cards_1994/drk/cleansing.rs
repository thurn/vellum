// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleansing {W}{W}{W}
//! Sorcery
//!
//! For each land, destroy that land unless any player pays 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cleansing
    .abilities(&[Ability::spell().effect(&for_each_object(
        permanents(land()),
        &unless_any(
            &destroy(Objects::Each),
            Players::EachPlayer,
            Cost::part(&CostPart::Life(1)),
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLEANSING: &str = Card::Cleansing;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        // Each land is asked about on its own, of each player in turn order until one pays. Any
        // player may pay for any land: the opponent pays for one of the caster's, the caster for
        // another, and the third is destroyed.
        Scenario::new("Cleansing: any player may pay for any land")
            .battlefield(P0, &[PLAINS; 3])
            .hand(P0, &[CLEANSING])
            .actions(&[
                ME.casts(CLEANSING),
                Resolve,
                ME.no(),
                THEM.yes(),
                ME.yes(),
                ME.no(),
                THEM.no(),
                ME.controls(PLAINS, 2),
                ME.has(Zone::Graveyard, PLAINS, 1),
                ME.life(19),
                THEM.life(19),
            ]),
    ];
}
