// Generated from the card store by `just card header`: notes go below the end marker.
//! The Arkenstone {5}
//! Legendary Artifact
//!
//! Creatures you control get +1/+1.
//! At the beginning of your end step, draw a card.
//!
//! Seek the Heart {2}{W}
//! Sorcery — Adventure
//!
//! Search your library for a legendary creature card, reveal it, put it into your hand, then
//! shuffle. (Then exile this card. You may cast the artifact later from exile.)
// End of the generated card header.
// Provisional (unread 22a6331608fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TheArkenstone,
    PrintedShape::TheArkenstone,
    &[
        Printed::TheArkenstone.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&draw(you(), 1)),
        ]),
        Printed::SeekTheHeart.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
            Found::RevealToHand,
        ))]),
    ],
);
