// Generated from the card store by `just card header`: notes go below the end marker.
//! Cerebral Download {4}{U}
//! Instant
//!
//! Surveil X, where X is the number of artifacts you control. Then draw three cards. (To surveil X,
//! look at the top X cards of your library, then put any number of them into your graveyard and the
//! rest on top of your library in any order.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CerebralDownload
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Surveil {
            player: you(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
        },
        draw(you(), 3),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
