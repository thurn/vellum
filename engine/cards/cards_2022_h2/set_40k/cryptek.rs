// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptek {3}{B}
//! Artifact Creature — Necron Wizard, 3/3
//!
//! {1}{B}, {T}: Choose another target artifact creature you control. When that creature dies this
//! turn, return it to the battlefield tapped under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cryptek
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))
                .other(),
            )
            .effect(&delay_with(1, target())),
        Ability::triggered(&Trigger::carried_dies_this_turn()).effect(&put_onto_battlefield(
            &PutOnto {
                tapped: true,
                ..onto_battlefield_under(that_card(), you())
            },
        )),
    ])
    .card();
