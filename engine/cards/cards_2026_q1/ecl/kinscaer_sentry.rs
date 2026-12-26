// Generated from the card store by `just card header`: notes go below the end marker.
//! Kinscaer Sentry {1}{W}
//! Creature — Kithkin Soldier, 2/2
//!
//! First strike, lifelink
//! Whenever this creature attacks, you may put a creature card with mana value X or less from your
//! hand onto the battlefield tapped and attacking, where X is the number of attacking creatures you
//! control.
// End of the generated card header.
// Provisional (unread c2f077680d3f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, PutOnto};

pub static CARD: CardDef = Printed::KinscaerSentry
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .effect(&sequence(&[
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
                            StatValue::Amount(&Amount::Count(&permanents(Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Whose(&Players::You),
                                Filter::Attacking,
                            ])))),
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
        ]))])
    .card();
