// Generated from the card store by `just card header`: notes go below the end marker.
//! Underhanded Designs {1}{B}
//! Enchantment
//!
//! Whenever an artifact you control enters, you may pay {1}. If you do, each opponent loses 1 life
//! and you gain 1 life.
//! {1}{B}, Sacrifice this enchantment: Destroy target creature. Activate only if you control two or
//! more artifacts.
// End of the generated card header.
// Provisional (unread ab3b0c20f922, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::UnderhandedDesigns
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &sequence(&[lose_life(each_opponent(), 1), gain_life(you(), 1)]),
            ),
        ])),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
    ])
    .card();
