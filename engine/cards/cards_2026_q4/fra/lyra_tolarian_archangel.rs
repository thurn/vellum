// Generated from the card store by `just card header`: notes go below the end marker.
//! Lyra, Tolarian Archangel {1}{U}{U}
//! Legendary Creature — Angel Wizard, 3/3
//!
//! Flying
//! At the beginning of each end step, if you've drawn three or more cards this turn, create a 3/3
//! blue Angel creature token with flying.
//! {3}{U}{U}: Until end of turn, whenever Lyra deals combat damage to a player, draw two cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};
// Token printings as made by: Lyra, Tolarian Archangel
static ANGEL: CardDef = Token::AngelTokenU.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LyraTolarianArchangel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&create_tokens(you(), &ANGEL, 1)),
        Ability::activated(Cost::mana(mana("{3}{U}{U}"))).effect(&delay_with(2, this())),
        // "Whenever Lyra deals combat damage": the delayed ability names Lyra as the carried
        // object, because a delayed ability has no permanent of its own to be "this".
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::Carried(Filter::Any),
                    Dealing::Combat,
                    DealtTo::Player,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&draw(you(), 2)),
    ])
    .card()
    .creating(&[&ANGEL]);
