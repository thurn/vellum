// Generated from the card store by `just card header`: notes go below the end marker.
//! Asari Captain {3}{R}{W}
//! Creature — Human Samurai, 4/3
//!
//! Haste
//! Whenever a Samurai or Warrior you control attacks alone, it gets +1/+0 until end of turn for
//! each Samurai or Warrior you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::attacks_alone(
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Samurai),
            Filter::Whose(&Players::You),
        ]),
        Filter::All(&[
            Filter::Subtype(Subtype::Warrior),
            Filter::Whose(&Players::You),
        ]),
    ])),
    Players::You,
);

pub static CARD: CardDef = Printed::AsariCaptain
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::plus_pt_by(
            &Amount::Count(&permanents(Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Subtype(Subtype::Samurai),
                    Filter::Whose(&Players::You),
                ]),
                Filter::All(&[
                    Filter::Subtype(Subtype::Warrior),
                    Filter::Whose(&Players::You),
                ]),
            ]))),
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
