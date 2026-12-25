// Generated from the card store by `just card header`: notes go below the end marker.
//! Glister Bairn {2}{G/U}{G/U}{G/U}
//! Creature — Ouphe, 1/4
//!
//! Vivid — At the beginning of combat on your turn, another target creature you control gets +X/+X
//! until end of turn, where X is the number of colors among permanents you control.
// End of the generated card header.
// Provisional (unread f9155ed3e201, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlisterBairn
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .where_x()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
                    &Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();
