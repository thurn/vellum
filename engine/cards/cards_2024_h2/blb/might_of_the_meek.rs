// Generated from the card store by `just card header`: notes go below the end marker.
//! Might of the Meek {R}
//! Instant
//!
//! Target creature gains trample until end of turn. It also gets +1/+0 until end of turn if you
//! control a Mouse.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightOfTheMeek
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
            if_then(
                exists(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mouse),
                    yours(),
                ]))),
                &modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
            ),
            draw(you(), 1),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
