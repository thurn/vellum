// Generated from the card store by `just card header`: notes go below the end marker.
//! Mausoleum Turnkey {3}{B}
//! Creature — Ogre Rogue, 3/2
//!
//! When this creature enters, return target creature card of an opponent's choice from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MausoleumTurnkey
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature_card_of_opponents_choice_in_your_graveyard())
        .effect(&return_to_hand(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THIS: &str = Card::MausoleumTurnkey;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const SWAMPS: &[&str] = &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The opponent chooses which creature card returns")
            .battlefield(P0, SWAMPS)
            .hand(P0, &[THIS])
            .graveyard(P0, &[BEARS, GIANT])
            .actions(&[
                ME.casts(THIS),
                Resolve,
                THEM.targets(GIANT),
                Resolve,
                ME.has(Zone::Hand, GIANT, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("Mausoleum Turnkey's controller chooses which opponent chooses")
            .seats(3)
            .battlefield(P0, SWAMPS)
            .hand(P0, &[THIS])
            .graveyard(P0, &[BEARS, GIANT])
            .actions(&[
                ME.casts(THIS),
                Resolve,
                ME.chooses_player(Player(P2)),
                Player(P2).targets(BEARS),
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                ME.has(Zone::Graveyard, GIANT, 1),
            ]),
    ];
}
