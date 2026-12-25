// Generated from the card store by `just card header`: notes go below the end marker.
//! Braulios of Pheres Band {3}{G}{G}
//! Legendary Creature — Centaur Scout, */*
//!
//! Braulios's power and toughness are each equal to the number of lands you control.
//! Whenever Braulios attacks, draw a card, then you may put a land card from your hand onto the
//! battlefield.
// End of the generated card header.
// Provisional (unread b2d701e341b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrauliosOfPheresBand
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        whenever_attacks(&sequence(&[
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
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
