// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Javelineer {2}{B}
//! Creature — Human Warrior, 3/2
//!
//! Whenever you attack, target attacking creature gets +1/+0 until end of turn. When that creature
//! dies this turn, surveil 1. (Look at the top card of your library. You may put that card into
//! your graveyard.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimJavelineer
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&surveil(you(), 1)),
    ])
    .card();
