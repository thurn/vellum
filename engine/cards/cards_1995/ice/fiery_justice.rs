// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Justice {R}{G}{W}
//! Sorcery
//!
//! Fiery Justice deals 5 damage divided as you choose among any number of targets. Target opponent
//! gains 5 life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryJustice
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::any_target().range(0, 5), TargetSpec::opponent()])
        .effect(&sequence(&[
            deal_divided(5),
            gain_life(nth_target_player(1), 5),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::FieryJustice;

    pub const SCENARIOS: &[Scenario] = &[
        // The five life arrives before the game looks for a player at 0 or less.
        Scenario::new("The opponent dealt lethal damage gains 5 before state-based actions")
            .battlefield(P0, &[Card::Mountain, Card::Forest, Card::Plains])
            .hand(P0, &[SPELL])
            .life(P1, 3)
            .actions(&[
                ME.casts(SPELL),
                ME.target_count(1),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(3),
            ]),
    ];
}
