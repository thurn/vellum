// Generated from the card store by `just card header`: notes go below the end marker.
//! Tajuru Archer {2}{G}
//! Creature — Elf Archer Ally, 1/2
//!
//! Whenever this creature or another Ally you control enters, you may have this creature deal
//! damage to target creature with flying equal to the number of Allies you control.
// End of the generated card header.
// Provisional (unread e22531da51af, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TajuruArcher
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .recipient_first()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ))])
    .card();
