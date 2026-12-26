// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallifrey Stands {4}{W}{U}
//! Legendary Enchantment
//!
//! When Gallifrey Stands enters, return all Doctor cards from your graveyard to your hand.
//! At the beginning of your upkeep, you may put a Doctor creature card from your hand onto the
//! battlefield. Then if you control thirteen or more Doctors, you win the game.
// End of the generated card header.
// Provisional (unread ffb1b79677a7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GallifreyStands
    .abilities(&[
        when_enters(&return_to_hand(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::Subtype(Subtype::Doctor),
        ))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Subtype(Subtype::Doctor),
                        ]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Doctor),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(13),
                ),
                &win_game(you()),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card();
