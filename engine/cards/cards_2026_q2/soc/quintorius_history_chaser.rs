// Generated from the card store by `just card header`: notes go below the end marker.
//! Quintorius, History Chaser {2}{R}{W}
//! Legendary Planeswalker — Quintorius, loyalty 5
//!
//! Whenever one or more cards leave your graveyard, create a 3/2 red and white Spirit creature
//! token.
//! +1: You may discard a card. If you do, draw two cards, then mill a card.
//! −4: Spirits you control gain double strike and vigilance until end of turn.
//! Quintorius, History Chaser can be your commander.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Quintorius, History Chaser
static SPIRIT: CardDef = Token::SpiritTokenWr32.card();

pub static CARD: CardDef = Printed::QuintoriusHistoryChaser
    .abilities(&[
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&create_tokens(you(), &SPIRIT, 1)),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &sequence(&[draw(you(), 2), mill(you(), 1)])),
        ])),
        Ability::activated(Cost::loyalty(-4)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Spirit),
            ])),
            &[Modification::AddKeywords(
                Keywords::DOUBLE_STRIKE.union(Keywords::VIGILANCE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop, Join::Then])])
    .card()
    .creating(&[&SPIRIT]);
