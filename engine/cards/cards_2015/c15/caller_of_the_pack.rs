// Generated from the card store by `just card header`: notes go below the end marker.
//! Caller of the Pack {5}{G}{G}
//! Creature — Beast, 8/6
//!
//! Trample
//! Myriad (Whenever this creature attacks, for each opponent other than defending player, you may
//! create a token copy that's tapped and attacking that player or a planeswalker they control.
//! Exile the tokens at end of combat.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallerOfThePack
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::myriad()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CALLER: &str = Card::CallerOfThePack;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Caller of the Pack's myriad token tramples over a blocker and is exiled at end of combat",
    )
    .seats(3)
    .battlefield(P0, &[CALLER])
    .battlefield(P2, &[BEARS])
    .actions(&[
        ME.attacks_with(CALLER),
        ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
        Resolve,
        ME.yes(),
        Player(P2).chooses(DecisionKind::Blocker, BEARS),
        advance_to(1, TurnStep::EndOfCombat),
        ME.controls(CALLER, 2),
        Resolve,
        ME.controls(CALLER, 1),
        THEM.life(12),
        Player(P2).life(14),
    ])];
}
