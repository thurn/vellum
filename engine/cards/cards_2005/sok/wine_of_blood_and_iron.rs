// Generated from the card store by `just card header`: notes go below the end marker.
//! Wine of Blood and Iron {3}
//! Artifact
//!
//! {4}: Target creature gets +X/+0 until end of turn, where X is its power. Sacrifice this artifact
//! at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 27cd58149767, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::WineOfBloodAndIron
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}")))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::plus_pt_by(
                        &Amount::Power(Objects::Target(SpecIx::new(0))),
                        &Amount::Fixed(0),
                    )],
                    Duration::EndOfTurn,
                ),
                delay(1),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(this())),
    ])
    .card();
