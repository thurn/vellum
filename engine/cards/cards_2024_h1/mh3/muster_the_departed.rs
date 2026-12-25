// Generated from the card store by `just card header`: notes go below the end marker.
//! Muster the Departed {2}{W}
//! Enchantment
//!
//! When this enchantment enters, create a 1/1 white Spirit creature token with flying.
//! Morbid — At the beginning of your end step, if a creature died this turn, populate. (Create a
//! token that's a copy of a creature token you control.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MusterTheDeparted
    .abilities(&[
        when_enters(&create_tokens(you(), &SPIRIT, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&populate()),
    ])
    .flavor_words(&[FlavorWord::new(1, "Morbid")])
    .card()
    .creating(&[&SPIRIT]);
