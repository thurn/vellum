// Generated from the card store by `just card header`: notes go below the end marker.
//! Gadwick, the Wizened {X}{U}{U}{U}
//! Legendary Creature — Human Wizard, 3/3
//!
//! When Gadwick enters, draw X cards.
//! Whenever you cast a blue spell, tap target nonland permanent an opponent controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GadwickTheWizened
    .abilities(&[
        when_enters(&Effect::Draw {
            player: you(),
            count: Amount::X,
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
