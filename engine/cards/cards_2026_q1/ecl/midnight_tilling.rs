// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Tilling {1}{G}
//! Instant
//!
//! Mill four cards, then you may return a permanent card from among them to your hand. (To mill
//! four cards, put the top four cards of your library into your graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MidnightTilling
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(you(), 4),
        may_choose(
            you(),
            Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
