// Generated from the card store by `just card header`: notes go below the end marker.
//! Éowyn, Shieldmaiden {2}{U}{R}{W}
//! Legendary Creature — Human Knight, 5/4
//!
//! First strike
//! At the beginning of combat on your turn, if another Human entered the battlefield under your
//! control this turn, create two 2/2 red Human Knight creature tokens with trample and haste. Then
//! if you control six or more Humans, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN_KNIGHT: CardDef = Token::HumanKnightToken
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();

const HUMAN: Filter = Filter::Subtype(Subtype::Human);

/// "If you control six or more Humans."
const SIX_HUMANS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        HUMAN,
        Filter::Whose(&Players::You),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(6),
);

pub static CARD: CardDef = Printed::EowynShieldmaiden
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::EnteredThisTurnUnder {
                players: Players::You,
                filter: &HUMAN,
                another: true,
            })
            .effect(&sequence(&[
                create_tokens(you(), &HUMAN_KNIGHT, 2),
                if_then(SIX_HUMANS, &draw(you(), 1)),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card()
    .creating(&[&HUMAN_KNIGHT]);
