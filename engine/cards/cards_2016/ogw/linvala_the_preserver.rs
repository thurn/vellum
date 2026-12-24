// Generated from the card store by `just card header`: notes go below the end marker.
//! Linvala, the Preserver {4}{W}{W}
//! Legendary Creature — Angel, 5/5
//!
//! Flying
//! When Linvala enters, if an opponent has more life than you, you gain 5 life.
//! When Linvala enters, if an opponent controls more creatures than you, create a 3/3 white Angel
//! creature token with flying.
// End of the generated card header.
// Provisional (unread cbf145a5cd1a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Linvala, the Preserver
static ANGEL: CardDef = Token::AngelTokenW33.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LinvalaThePreserver
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Most(Players::EachOpponent, &Amount::Life(Players::You)),
                Comparison::MoreThan,
                Amount::Life(Players::You),
            ))
            .effect(&gain_life(you(), 5)),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                Comparison::MoreThan,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            ))
            .effect(&create_tokens(you(), &ANGEL, 1)),
    ])
    .card()
    .creating(&[&ANGEL]);
