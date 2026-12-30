// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomsday Specter {2}{U}{B}
//! Creature — Specter, 2/3
//!
//! Flying
//! When this creature enters, return a blue or black creature you control to its owner's hand.
//! Whenever this creature deals combat damage to a player, look at that player's hand and choose a
//! card from it. The player discards that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoomsdaySpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            choose(
                you(),
                cards_in(
                    Zone::Battlefield,
                    &you(),
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Colors(Colors::BLUE),
                        ]),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Colors(Colors::BLACK),
                        ]),
                    ]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            look_at(you(), hand_of(&that_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &that_player(), Filter::Any),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::And]).refers(&[
            (1, Reference::It),
            (2, Reference::That(ReferenceNoun::Card)),
        ]),
    ])
    .card();

