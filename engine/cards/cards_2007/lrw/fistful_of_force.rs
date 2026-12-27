// Generated from the card store by `just card header`: notes go below the end marker.
//! Fistful of Force {1}{G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. Clash with an opponent. If you win, that creature
//! gets an additional +2/+2 and gains trample until end of turn. (Each clashing player reveals the
//! top card of their library, then puts that card on their choice of the top or bottom. A player
//! wins if their card had a greater mana value.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FistfulOfForce
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            clash_with_an_opponent(),
            if_then(
                if_you_win_the_clash(),
                &modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 2),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
