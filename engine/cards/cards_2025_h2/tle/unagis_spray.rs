// Generated from the card store by `just card header`: notes go below the end marker.
//! Unagi's Spray {U}
//! Instant
//!
//! Target creature gets -4/-0 until end of turn. If you control a Fish, Octopus, Otter, Seal,
//! Serpent, or Whale, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnagisSpray
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-4, 0)],
                Duration::EndOfTurn,
            ),
            if_then(
                exists(&permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Fish),
                        Filter::Subtype(Subtype::Octopus),
                        Filter::Subtype(Subtype::Otter),
                        Filter::Subtype(Subtype::Seal),
                        Filter::Subtype(Subtype::Serpent),
                        Filter::Subtype(Subtype::Whale),
                    ]),
                    Filter::Whose(&Players::You),
                ]))),
                &draw(you(), 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
