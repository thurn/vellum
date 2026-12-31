// Generated from the card store by `just card header`: notes go below the end marker.
//! Tithe {W}
//! Instant
//!
//! Search your library for a Plains card. If target opponent controls more lands than you, you may
//! search your library for an additional Plains card. Reveal those cards, put them into your hand,
//! then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[land(), yours()])));

/// "Target opponent controls more lands than you": [`Amount::Most`] reads the count with the
/// targeted player as "you".
const THEY_HAVE_MORE_LANDS: Condition = Condition::Compare(
    Amount::Most(target_player(), &YOUR_LANDS),
    Comparison::MoreThan,
    YOUR_LANDS,
);

pub static CARD: CardDef = Printed::Tithe
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&if_else(
            THEY_HAVE_MORE_LANDS,
            &Effect::Search {
                player: you(),
                filter: Filter::Subtype(Subtype::Plains),
                count: Amount::Fixed(2),
                found: Found::RevealToHand,
            },
            &search(
                you(),
                Filter::Subtype(Subtype::Plains),
                Found::RevealToHand,
            ),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
