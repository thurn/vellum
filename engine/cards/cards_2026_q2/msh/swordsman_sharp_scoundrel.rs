// Generated from the card store by `just card header`: notes go below the end marker.
//! Swordsman, Sharp Scoundrel {1}{B}
//! Legendary Creature — Human Hero Villain, 2/2
//!
//! Whenever another Villain you control enters, attach up to one target Equipment you control to
//! target creature you control.
//! Whenever an equipped creature you control attacks, it connives. (Draw a card, then discard a
//! card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Villain),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Equipped,
    ])),
);

pub static CARD: CardDef = Printed::SwordsmanSharpScoundrel
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .targeting(&[
                TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
            ])
            .effect(&attach(target(), nth_target(1))),
        Ability::triggered(&TRIGGER_1).effect(&Effect::Keyword(&KeywordEffect::Connive {
            objects: Objects::TriggeredOn,
            count: Amount::Fixed(1),
        })),
    ])
    .card();
