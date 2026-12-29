// Generated from the card store by `just card header`: notes go below the end marker.
//! Homer, the Hermit {B}{G}{U}
//! Legendary Creature — Crab Druid, 0/9
//!
//! Landfall — Whenever a land you control enters, any number of target players each mill X cards,
//! where X is twice the number of Crabs, Lobsters, Nautiluses, Starfish, and/or Trilobites you
//! control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HomerTheHermit
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .where_x()
        .target(&TargetSpec::up_to(u8::MAX, TargetKind::Player, Filter::Any))
        .effect(&Effect::Mill {
            player: target_player(),
            count: Amount::Times(
                2,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Crab),
                        Filter::Subtype(Subtype::Lobster),
                        Filter::Subtype(Subtype::Nautilus),
                        Filter::Subtype(Subtype::Starfish),
                        Filter::Subtype(Subtype::Trilobite),
                    ]),
                    Filter::Whose(&Players::You),
                ]))),
            ),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
