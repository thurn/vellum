// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinging Cave Crawler {2}{B}
//! Creature — Insect Horror, 1/3
//!
//! Deathtouch
//! Descend 4 — Whenever this creature attacks, if there are four or more permanent cards in your
//! graveyard, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingingCaveCrawler
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            )),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)]))])
    .flavor_words(&[FlavorWord::new(0, "Descend 4")])
    .card();
