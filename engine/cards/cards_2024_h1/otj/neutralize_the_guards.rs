// Generated from the card store by `just card header`: notes go below the end marker.
//! Neutralize the Guards {2}{B}
//! Instant
//!
//! Creatures target opponent controls get -1/-1 until end of turn. Surveil 2. (Look at the top two
//! cards of your library, then put any number of them into your graveyard and the rest on top of
//! your library in any order.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeutralizeTheGuards
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            modify(
                permanents_controlled_by(&target_player(), creature()),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            surveil(you(), 2),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NEUTRALIZE: &str = Card::NeutralizeTheGuards;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Neutralize the Guards shrinks only the opponent's creatures, then surveils",
    )
    .battlefield(P0, &[Prop::Vanilla, Card::Swamp, Card::Swamp, Card::Swamp])
    .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
    .hand(P0, &[NEUTRALIZE])
    .library(P0, &[Card::Plains, Card::Island, Card::Swamp])
    .actions(&[
        ME.casts(NEUTRALIZE),
        Resolve,
        ME.picks_up_to(Card::Plains),
        ME.done_picking(),
        THEM.pt(Prop::GreenCreature, 1, 1),
        THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
        ME.pt(Prop::Vanilla, 2, 1),
        ME.has(Zone::Graveyard, Card::Plains, 1),
        ME.library_top(&[Card::Island, Card::Swamp]),
    ])];
}
