// Generated from the card store by `just card header`: notes go below the end marker.
//! Warchief Giant {3}{R}{R}
//! Creature — Giant Warrior, 5/3
//!
//! Haste
//! Myriad (Whenever this creature attacks, for each opponent other than defending player, you may
//! create a token copy that's tapped and attacking that player or a planeswalker they control.
//! Exile the tokens at end of combat.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarchiefGiant
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::myriad()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIANT: &str = Card::WarchiefGiant;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Warchief Giant attacks the turn it is cast, and its myriad token leaves at end of combat",
    )
    .seats(3)
    .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .hand(P0, &[GIANT])
    .actions(&[
        ME.casts(GIANT),
        Resolve,
        ME.passes(),
        ME.attacks_with(GIANT),
        ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
        Resolve,
        ME.yes(),
        advance_to(1, TurnStep::EndOfCombat),
        ME.controls(GIANT, 2),
        Resolve,
        ME.controls(GIANT, 1),
        THEM.life(15),
        Player(P2).life(15),
    ])];
}
