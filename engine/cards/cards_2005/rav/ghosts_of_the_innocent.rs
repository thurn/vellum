// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghosts of the Innocent {5}{W}{W}
//! Creature — Spirit, 4/5
//!
//! If a source would deal damage to a permanent or player, it deals half that damage, rounded down,
//! to that permanent or player instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostsOfTheInnocent
    .abilities(&[Ability::replacing(&Replacement::halves_damage_matching(
        &DamageMatch::ANY,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GHOSTS: &str = Card::GhostsOfTheInnocent;
    const FURNACE: &str = Card::FurnaceOfRath;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // The ruling: "if a source would deal 3 damage, Ghosts of the Innocent would make it 1
        // damage, then Furnace of Rath would make it 2 damage, if the player chose to apply the
        // effects in that order."
        Scenario::new("Lightning Bolt halved by Ghosts of the Innocent and then doubled deals 2")
            .interaction(&[FURNACE, BOLT])
            .battlefield(P0, &[GHOSTS, FURNACE, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(ME),
                Resolve,
                ME.picks(GHOSTS),
                ME.life(18),
            ]),
        Scenario::new("Lightning Bolt doubled and then halved by Ghosts of the Innocent deals 3")
            .interaction(&[FURNACE, BOLT])
            .battlefield(P0, &[GHOSTS, FURNACE, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(ME),
                Resolve,
                ME.picks(FURNACE),
                ME.life(17),
            ]),
    ];
}
