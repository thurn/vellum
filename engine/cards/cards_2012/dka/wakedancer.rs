// Generated from the card store by `just card header`: notes go below the end marker.
//! Wakedancer {2}{B}
//! Creature — Human Shaman, 2/2
//!
//! Morbid — When this creature enters, if a creature died this turn, create a 2/2 black Zombie
//! creature token.
// End of the generated card header.
// Provisional (unread d0e9a9e58f55, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wakedancer
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::Wakedancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&create_tokens(you(), &ZOMBIE, 1))])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card()
    .creating(&[&ZOMBIE]);
