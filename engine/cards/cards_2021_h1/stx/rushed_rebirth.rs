// Generated from the card store by `just card header`: notes go below the end marker.
//! Rushed Rebirth {B}{G}
//! Instant
//!
//! Choose target creature. When that creature dies this turn, search your library for a creature
//! card with lesser mana value, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LESSER: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(
        Stat::ManaValue,
        Comparison::LessThan,
        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
    ),
]);

pub static CARD: CardDef = Printed::RushedRebirth
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&delay_with(1, target())),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&search(you(), LESSER, Found::OntoBattlefieldTapped)),
    ])
    .card();
