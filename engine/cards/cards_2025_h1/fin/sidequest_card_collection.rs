// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidequest: Card Collection {3}{U}
//! Enchantment
//!
//! When this enchantment enters, draw three cards, then discard two cards.
//! At the beginning of your end step, if eight or more cards are in your graveyard, transform this
//! enchantment.
//!
//! Magicked Card
//! Artifact — Vehicle, 4/4
//!
//! Flying
//! Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EIGHT_CARDS_IN_YOUR_GRAVEYARD: Condition = Condition::Compare(
    Amount::Count(&cards_in(Zone::Graveyard, &Players::You, Filter::Any)),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = card_with_shape(
    Card::SidequestCardCollection,
    PrintedShape::SidequestCardCollection,
    &[
        Printed::SidequestCardCollection.abilities(&[
            when_enters(&sequence(&[draw(you(), 3), discard(you(), 2)])),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&EIGHT_CARDS_IN_YOUR_GRAVEYARD)
                .effect(&transform(this())),
        ]),
        Printed::MagickedCard
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::crew(1)]),
    ],
);
