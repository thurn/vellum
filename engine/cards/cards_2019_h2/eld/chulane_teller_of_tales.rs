// Generated from the card store by `just card header`: notes go below the end marker.
//! Chulane, Teller of Tales {2}{G}{W}{U}
//! Legendary Creature — Human Druid, 2/4
//!
//! Vigilance
//! Whenever you cast a creature spell, draw a card, then you may put a land card from your hand
//! onto the battlefield.
//! {3}, {T}: Return target creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 8d2ec5af0d64, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChulaneTellerOfTales
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ])),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
