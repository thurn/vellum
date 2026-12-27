// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Trap {2}{B}{B}
//! Instant — Trap
//!
//! If an opponent had three or more cards put into their graveyard from anywhere this turn, you may
//! pay {0} rather than pay this spell's mana cost.
//! Exile target player's graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousTrap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&exile(graveyard_of(&target_player())))])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                        &Filter::Not(&Filter::Token),
                        None,
                    )),
                    Span::ThisTurn,
                ),
            ),
            Comparison::AtLeast,
            Amount::Fixed(3),
        ),
        mana("{0}"),
        &[],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
