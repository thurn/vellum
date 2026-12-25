// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiora, Sovereign of the Deep {3}{G}{U}
//! Legendary Creature — Merfolk Noble, 4/5
//!
//! Vigilance, ward {3}
//! Whenever you cast a Kraken, Leviathan, Octopus, or Serpent spell from your hand, look at the top
//! X cards of your library, where X is that spell's mana value. You may cast a spell with mana
//! value less than X from among them without paying its mana cost. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const X: Amount = Amount::ManaValue(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::KioraSovereignOfTheDeep
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::triggered(&Trigger::casts_from(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Kraken),
                Filter::Subtype(Subtype::Leviathan),
                Filter::Subtype(Subtype::Octopus),
                Filter::Subtype(Subtype::Serpent),
            ]),
            Zone::Hand,
        ))
        .effect(&dig_may_cast_free_below(
            you(),
            X,
            &X,
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .card();
