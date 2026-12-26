// Generated from the card store by `just card header`: notes go below the end marker.
//! Touch of Moonglove {B}
//! Instant
//!
//! Target creature you control gets +1/+0 and gains deathtouch until end of turn. Whenever a
//! creature dealt damage by that creature dies this turn, its controller loses 2 life. (Any amount
//! of damage a creature with deathtouch deals to a creature is enough to destroy it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DEALT_DAMAGE_BY_CARRIED,
    ])),
);

pub static CARD: CardDef = Printed::TouchOfMoonglove
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::DEATHTOUCH),
                    ],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&DIES.until(Duration::EndOfTurn))
            .effect(&lose_life(controller_of(that_card()), 2)),
    ])
    .card();
