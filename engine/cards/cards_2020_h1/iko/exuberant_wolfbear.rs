// Generated from the card store by `just card header`: notes go below the end marker.
//! Exuberant Wolfbear {3}{G}
//! Creature — Wolf Bear, 4/4
//!
//! Whenever this creature attacks, you may have the base power and toughness of target Human you
//! control become equal to this creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExuberantWolfbear
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Subtype(Subtype::Human),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&may(
            you(),
            &modify(
                target(),
                &[Modification::SetBasePt(
                    &Amount::Power(Objects::This),
                    &Amount::Toughness(Objects::This),
                )],
                Duration::EndOfTurn,
            ),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
