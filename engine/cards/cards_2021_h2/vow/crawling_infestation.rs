// Generated from the card store by `just card header`: notes go below the end marker.
//! Crawling Infestation {2}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may mill two cards. (You may put the top two cards of your
//! library into your graveyard.)
//! Whenever one or more creature cards are put into your graveyard from anywhere during your turn,
//! create a 1/1 green Insect creature token. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSECT: CardDef = Token::InsectToken.card();

const CREATURE_CARDS_BURIED: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard { from: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
)
.whose(Players::You)
.batched();

pub static CARD: CardDef = Printed::CrawlingInfestation
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &mill(you(), 2))),
        Ability::triggered(&CREATURE_CARDS_BURIED)
            .only_if(&Condition::TurnOf(Players::You))
            .effect(&create_tokens(you(), &INSECT, 1))
            .triggers_once_each_turn(),
    ])
    .card()
    .creating(&[&INSECT]);
