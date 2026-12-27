// Generated from the card store by `just card header`: notes go below the end marker.
//! Needlebite Trap {5}{B}{B}
//! Instant — Trap
//!
//! If an opponent gained life this turn, you may pay {B} rather than pay this spell's mana cost.
//! Target player loses 5 life and you gain 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeedlebiteTrap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            lose_life(target_player(), 5),
            gain_life(you(), 5),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Tally(Players::EachOpponent, Tally::LifeGained, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        mana("{B}"),
        &[],
    )])
    .card();
