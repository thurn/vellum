// Generated from the card store by `just card header`: notes go below the end marker.
//! Weather Maker {3}
//! Artifact
//!
//! Landfall — Whenever a land you control enters, put a charge counter on this artifact.
//! {T}: Add one mana of any color.
//! {T}, Remove two charge counters from this artifact: Add {C}{C}.
//! {T}, Remove three charge counters from this artifact: It deals 3 damage to any target.
// End of the generated card header.
// Provisional (unread fb979995ddb5, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::WeatherMaker
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove_n(CounterKind::Charge, 2)]),
            ManaSet::of(ManaColor::Colorless, 2),
        ),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_n(CounterKind::Charge, 3),
        ]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
