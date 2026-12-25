// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana the Faultless {W}
//! Legendary Creature — Human Cleric, 1/1
//!
//! Whenever another creature or planeswalker you control enters, you gain 1 life.
//! {1}, {T}, Discard a card: Another target creature or planeswalker you control gains hexproof
//! until end of turn.
// End of the generated card header.
// Provisional (unread a000ba277d4c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

pub static CARD: CardDef = Printed::LilianaTheFaultless
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            )
            .other(),
        )
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
