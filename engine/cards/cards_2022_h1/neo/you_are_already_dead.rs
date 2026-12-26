// Generated from the card store by `just card header`: notes go below the end marker.
//! You Are Already Dead {B}
//! Instant
//!
//! Destroy target creature that was dealt damage this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YouAreAlreadyDead
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::DealtDamageThisTurn]),
        ))
        .effect(&sequence(&[destroy(target()), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEAD: &str = Card::YouAreAlreadyDead;
    /// A 3/3 creature, which 2 damage leaves alive.
    const GIANT: &str = Card::HillGiant;
    const SHOCK: &str = Card::Shock;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "You Are Already Dead destroys a creature that was dealt damage and draws",
    )
    .interaction(&[GIANT, SHOCK])
    .battlefield(P0, &[Card::Mountain, Card::Swamp])
    .battlefield(P1, &[GIANT])
    .hand(P0, &[SHOCK, DEAD])
    .library(P0, &[Card::Swamp])
    .actions(&[
        ME.casts(SHOCK),
        ME.targets(GIANT),
        Resolve,
        THEM.controls(GIANT, 1),
        ME.casts(DEAD),
        Resolve,
        THEM.controls(GIANT, 0),
        ME.has_cards(Zone::Hand, 1),
    ])];
}
