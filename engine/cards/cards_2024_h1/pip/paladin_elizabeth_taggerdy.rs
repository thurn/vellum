// Generated from the card store by `just card header`: notes go below the end marker.
//! Paladin Elizabeth Taggerdy {1}{R}{W}
//! Legendary Creature — Human Knight, 3/2
//!
//! Battalion — Whenever Paladin Elizabeth Taggerdy and at least two other creatures attack, draw a
//! card, then you may put a creature card with mana value X or less from your hand onto the
//! battlefield tapped and attacking, where X is Paladin Elizabeth Taggerdy's power.
// End of the generated card header.
// Provisional (unread cd2f9302f43a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, PutOnto};

pub static CARD: CardDef = Printed::PaladinElizabethTaggerdy
    .abilities(&[Ability::triggered(&Trigger::BATTALION)
        .battalion()
        .where_x()
        .effect(&sequence(&[
            draw(you(), 1),
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::stat(
                                Stat::ManaValue,
                                Comparison::AtMost,
                                StatValue::Amount(&Amount::Power(Objects::This)),
                            ),
                        ]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    tapped: true,
                    attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                    ..onto_battlefield(those())
                }),
            ]),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();
