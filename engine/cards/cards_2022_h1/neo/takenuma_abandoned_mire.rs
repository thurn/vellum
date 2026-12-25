// Generated from the card store by `just card header`: notes go below the end marker.
//! Takenuma, Abandoned Mire
//! Legendary Land
//!
//! {T}: Add {B}.
//! Channel — {3}{B}, Discard this card: Mill three cards, then return a creature or planeswalker
//! card from your graveyard to your hand. This ability costs {1} less to activate for each
//! legendary creature you control.
// End of the generated card header.
// Provisional (unread ce4c66baf92f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TakenumaAbandonedMire
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::channel(mana("{3}{B}"))
            .costs_less_by(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))))
            .effect(&sequence(&[
                mill(you(), 3),
                sequence(&[
                    choose(
                        you(),
                        cards_in(
                            Zone::Graveyard,
                            &you(),
                            Filter::AnyOf(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Types(Types::PLANESWALKER),
                            ]),
                        ),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Hand, Place::None),
                    ),
                    return_to_hand(those()),
                ]),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
