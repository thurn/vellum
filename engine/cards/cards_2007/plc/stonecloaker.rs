// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonecloaker {2}{W}
//! Creature — Gargoyle, 3/2
//!
//! Flash
//! Flying
//! When this creature enters, return a creature you control to its owner's hand.
//! When this creature enters, exile target card from a graveyard.
// End of the generated card header.
// Provisional (unread d2143a16d445, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Stonecloaker
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        when_enters(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
