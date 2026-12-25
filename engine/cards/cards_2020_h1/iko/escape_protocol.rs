// Generated from the card store by `just card header`: notes go below the end marker.
//! Escape Protocol {1}{U}
//! Enchantment
//!
//! Whenever you cycle a card, you may pay {1}. When you do, exile target artifact or creature you
//! control, then return it to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (unread 85ac3db604d3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EscapeProtocol
    .abilities(&[
        Ability::triggered(
            &const { Trigger::cycles(Players::You, vellum_card::Subject::A(Filter::Any)) },
        )
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::Then])
        .effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield(those())),
            ]))
            .joined(&[vellum_card::Join::Stop, vellum_card::Join::Then]),
    ])
    .card();
