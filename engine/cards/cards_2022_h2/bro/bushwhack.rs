// Generated from the card store by `just card header`: notes go below the end marker.
//! Bushwhack {G}
//! Sorcery
//!
//! Choose one —
//! • Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
//! • Target creature you control fights target creature you don't control. (Each deals damage equal
//! to its power to the other.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC: Filter = Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]);

pub static CARD: CardDef = Printed::Bushwhack
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&search(you(), BASIC, Found::RevealToHand), &[]),
        Mode::new(
            &fight(target(), nth_target(1)),
            &[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
            ],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
