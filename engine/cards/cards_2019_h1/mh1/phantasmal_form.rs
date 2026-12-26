// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantasmal Form {2}{U}
//! Instant
//!
//! Until end of turn, up to two target creatures each have base power and toughness 3/3, gain
//! flying, and become blue Illusions in addition to their other colors and types.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantasmalForm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::AddColors(Colors::BLUE),
                    Modification::AddSubtype(Subtype::Illusion),
                ],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
