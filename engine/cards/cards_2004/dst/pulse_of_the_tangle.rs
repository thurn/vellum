// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulse of the Tangle {1}{G}{G}
//! Sorcery
//!
//! Create a 3/3 green Beast creature token. Then if an opponent controls more creatures than you,
//! return Pulse of the Tangle to its owner's hand.
// End of the generated card header.
// Provisional (unread 44419f87ac0b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pulse of the Tangle
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::PulseOfTheTangle
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &BEAST, 1),
        if_then(
            Condition::Compare(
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
            ),
            &return_to_hand(this()),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&BEAST]);
