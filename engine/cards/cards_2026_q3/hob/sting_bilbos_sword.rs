// Generated from the card store by `just card header`: notes go below the end marker.
//! Sting, Bilbo's Sword {2}
//! Legendary Artifact — Equipment
//!
//! Flash
//! When Sting enters, put a hone counter on Sting for each creature target opponent controls.
//! Attach Sting to up to one target creature you control. (Each hone counter on an Equipment grants
//! +1/+0 to equipped creature.)
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingBilbosSword
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .targeting(&[
                TargetSpec::opponent(),
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
            ])
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: this(),
                    kind: CounterKind::Hone,
                    count: Amount::Count(&permanents_controlled_by(
                        &target_player(),
                        Filter::Types(Types::CREATURE),
                    )),
                },
                attach(this(), nth_target(1)),
            ])),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::Name), (1, Reference::Name)])])
    .card();
