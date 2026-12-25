// Generated from the card store by `just card header`: notes go below the end marker.
//! Niambi, Esteemed Speaker {W}{U}
//! Legendary Creature — Human Cleric, 2/1
//!
//! Flash
//! When Niambi enters, you may return another target creature you control to its owner's hand. If
//! you do, you gain life equal to that creature's mana value.
//! {1}{W}{U}, {T}, Discard a legendary card: Draw two cards.
// End of the generated card header.
// Provisional (unread a41196077a2f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NiambiEsteemedSpeaker
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&sequence(&[
                may(you(), &return_to_hand(target())),
                if_then(
                    Condition::Did,
                    &Effect::GainLife {
                        player: you(),
                        amount: Amount::ManaValue(target()),
                    },
                ),
            ])),
        Ability::activated(Cost::of(
            mana("{1}{W}{U}"),
            &[
                CostPart::TAP,
                CostPart::discard(Filter::Supertypes(Supertypes::LEGENDARY)),
            ],
        ))
        .effect(&draw(you(), 2)),
    ])
    .card();
