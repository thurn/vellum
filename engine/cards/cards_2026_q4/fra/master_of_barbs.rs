// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Barbs {1}{R}
//! Creature — Lizard Bard, 2/1
//!
//! Menace
//! Whenever one or more opponents are dealt noncombat damage, creatures you control get +1/+0 until
//! end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Dealing;

const DAMAGED: Trigger = Trigger::player_dealt(Players::EachOpponent, Dealing::Noncombat).batched();

pub static CARD: CardDef = Printed::MasterOfBarbs
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&DAMAGED).effect(&modify(
        permanents(creature_you_control()),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::MasterOfBarbs;
    const RIFT: &str = Card::FlameRift;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        // One instruction damages both opponents, so the ability triggers once, for +1/+0.
        Scenario::setup()
            .titled("two opponents dealt noncombat damage together trigger Master of Barbs once")
            .seats(3)
            .interaction(&[RIFT])
            .battlefield(P0, &[SELF, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[RIFT])
            .actions(&[
                ME.casts(RIFT),
                Resolve,
                THEM.life(16),
                Player(P2).life(16),
                stack(1),
                Resolve,
                ME.pt(SELF, 3, 1),
            ]),
    ];
}
