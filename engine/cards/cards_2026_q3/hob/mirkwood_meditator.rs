// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirkwood Meditator {2}{U}
//! Creature — Elf Druid, 2/4
//!
//! Landfall — Whenever a land you control enters, you may have this creature's base power and
//! toughness become 4/2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MirkwoodMeditator
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&may(
        you(),
        &modify(
            this(),
            &[Modification::SetBasePt(
                &Amount::Fixed(4),
                &Amount::Fixed(2),
            )],
            Duration::EndOfTurn,
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
