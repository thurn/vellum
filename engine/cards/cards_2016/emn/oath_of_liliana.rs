// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Liliana {2}{B}
//! Legendary Enchantment
//!
//! When Oath of Liliana enters, each opponent sacrifices a creature of their choice.
//! At the beginning of each end step, if a planeswalker entered the battlefield under your control
//! this turn, create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (unread c20e77128a31, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Oath of Liliana
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::OathOfLiliana
    .abilities(&[
        when_enters(&sacrifice_chosen(
            each_opponent(),
            Filter::Types(Types::CREATURE),
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::EnteredMatching(&Filter::Types(Types::PLANESWALKER)),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
