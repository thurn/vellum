// Generated from the card store by `just card header`: notes go below the end marker.
//! Mendicant Core, Guidelight {W}{U}
//! Legendary Artifact Creature — Robot, */3
//!
//! Mendicant Core's power is equal to the number of artifacts you control.
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Max speed — Whenever you cast an artifact spell, you may pay {1}. If you do, copy it. (The copy
//! becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MendicantCoreGuidelight
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                yours(),
            ]))))],
        }),
        Ability::start_your_engines(),
        Ability::max_speed(
            Ability::triggered(&Trigger::casts(
                Players::You,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                if_then(
                    if_you_do(),
                    &Effect::CopySpell {
                        spells: Objects::TriggeredOn,
                        count: Amount::Fixed(1),
                        except: None,
                        new_targets: false,
                        controller: Players::You,
                    },
                ),
            ])),
        ),
    ])
    .card();
