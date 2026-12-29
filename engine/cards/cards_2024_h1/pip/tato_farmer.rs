// Generated from the card store by `just card header`: notes go below the end marker.
//! Tato Farmer {2}{G}
//! Creature — Zombie Mutant Peasant, 1/4
//!
//! Landfall — Whenever a land you control enters, you may get two rad counters.
//! {T}: Put target land card in a graveyard that was milled this turn onto the battlefield tapped
//! under your control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const LANDFALL: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TatoFarmer
    .abilities(&[
        Ability::triggered(&LANDFALL).landfall().effect(&may(
            you(),
            &add_player_counters(you(), CounterKind::Rad, 2),
        )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::GraveArrival(GraveArrival::Milled),
                ]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield_under(target(), Players::You)
            })),
    ])
    .card();
