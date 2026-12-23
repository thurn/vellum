// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Menu {1}{W}
//! Instant
//!
//! Choose one —
//! • Attack — Create a 2/2 white Knight creature token.
//! • Ability — Target creature gets +0/+4 until end of turn.
//! • Magic — Destroy target creature with power 4 or greater.
//! • Item — You gain 4 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Battle Menu
static KNIGHT: CardDef = Token::KnightToken.card();

pub static CARD: CardDef = Printed::BattleMenu
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&create_tokens(you(), &KNIGHT, 1), &[]).costed(ManaCost::NONE, Some("Attack")),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(0, 4)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        )
        .costed(ManaCost::NONE, Some("Ability")),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                power_at_least(4),
            ]))],
        )
        .costed(ManaCost::NONE, Some("Magic")),
        Mode::new(&gain_life(you(), 4), &[]).costed(ManaCost::NONE, Some("Item")),
    ]))])
    .card()
    .creating(&[&KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
