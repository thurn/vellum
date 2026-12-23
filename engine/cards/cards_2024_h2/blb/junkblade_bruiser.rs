// Generated from the card store by `just card header`: notes go below the end marker.
//! Junkblade Bruiser {3}{R/G}{R/G}
//! Creature — Raccoon Berserker, 4/5
//!
//! Trample
//! Whenever you expend 4, this creature gets +2/+1 until end of turn. (You expend 4 as you spend
//! your fourth total mana to cast spells during a turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JunkbladeBruiser
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::expends(Players::You, 4)).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    // Foggy Swamp Hunters's static ability reads a tally, so counting the mana spent makes the
    // layer results stale just as the expend trigger is matched.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Junkblade Bruiser sees the fourth mana spent while a static ability reads a tally",
    )
    .interaction(&[Card::FoggySwampHunters])
    .battlefield(
        P0,
        &[
            Card::JunkbladeBruiser,
            Card::FoggySwampHunters,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .hand(P0, &[Card::HillGiant])
    .actions(&[
        ME.casts(Card::HillGiant),
        Resolve,
        ME.pt(Card::JunkbladeBruiser, 6, 6),
    ])];
}
