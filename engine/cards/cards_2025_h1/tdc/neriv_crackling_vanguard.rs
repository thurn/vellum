// Generated from the card store by `just card header`: notes go below the end marker.
//! Neriv, Crackling Vanguard {2}{R}{W}{B}
//! Legendary Creature — Spirit Dragon, 4/4
//!
//! Flying, deathtouch
//! When Neriv enters, create two 1/1 red Goblin creature tokens.
//! Whenever Neriv attacks, exile a number of cards from the top of your library equal to the number
//! of differently named tokens you control. During any turn you attacked with a commander, you may
//! play those cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Neriv, Crackling Vanguard
static GOBLIN: CardDef = Token::GoblinToken.card();

const TOKEN_NAMES: Amount = Amount::Distinct(
    Quality::Name,
    &permanents(Filter::All(&[Filter::Token, yours()])),
);

pub static CARD: CardDef = Printed::NerivCracklingVanguard
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[
        when_enters(&create_tokens(you(), &GOBLIN, 2)),
        whenever_attacks(&sequence(&[
            exile(top_of_library_amount(&Players::You, &TOKEN_NAMES)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN
                    .played()
                    .only_if(&Condition::AttackedWith(Players::You, &Filter::Commander)),
            ),
        ])),
    ])
    .card()
    .creating(&[&GOBLIN]);
