// Generated from the card store by `just card header`: notes go below the end marker.
//! Kynaios and Tiro of Meletis {R}{G}{W}{U}
//! Legendary Creature — Human Soldier, 2/8
//!
//! At the beginning of your end step, draw a card. Each player may put a land card from their hand
//! onto the battlefield, then each opponent who didn't draws a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KynaiosAndTiroOfMeletis
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            draw(you(), 1),
            for_each_player(
                each_player(),
                &may_choose_hidden(
                    that_player(),
                    cards_in(Zone::Hand, &that_player(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            Effect::Draw {
                player: Players::Who(
                    &Players::EachOpponent,
                    &Condition::Compare(
                        Amount::Count(&matching(&those(), Filter::Owned(&Players::You))),
                        Comparison::Equal,
                        Amount::Fixed(0),
                    ),
                ),
                count: Amount::Fixed(1),
            },
        ])),
    ])
    .card();
