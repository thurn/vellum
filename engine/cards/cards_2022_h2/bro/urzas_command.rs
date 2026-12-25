// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Command {2}{U}{U}
//! Instant
//!
//! Choose two —
//! • Creatures you don't control get -2/-0 until end of turn.
//! • Create a tapped Powerstone token.
//! • Create a tapped 0/0 colorless Construct artifact creature token with "This token gets +1/+1
//! for each artifact you control."
//! • Scry 1, then draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CONSTRUCT_ABILITY, POWERSTONE};

static CONSTRUCT: CardDef = Token::ConstructToken.abilities(&[CONSTRUCT_ABILITY]).card();

pub static CARD: CardDef = Printed::UrzasCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &modify(
                    permanents(Filter::All(&[creature(), Filter::Not(&yours())])),
                    &[Modification::ModifyPt(-2, 0)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(&create_tapped_tokens(you(), &POWERSTONE, 1), &[]),
            Mode::new(&create_tapped_tokens(you(), &CONSTRUCT, 1), &[]),
            Mode::new(&sequence(&[scry(you(), 1), draw(you(), 1)]), &[]),
        ],
    ))])
    .card()
    .creating(&[&POWERSTONE, &CONSTRUCT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
