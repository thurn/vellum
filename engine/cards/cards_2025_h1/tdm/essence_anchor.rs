// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Anchor {2}{U}
//! Artifact
//!
//! At the beginning of your upkeep, surveil 1. (Look at the top card of your library. You may put
//! it into your graveyard.)
//! {T}: Create a 2/2 black Zombie Druid creature token. Activate only during your turn and only if
//! a card left your graveyard this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE_DRUID: CardDef = Token::ZombieDruidToken.card();

pub static CARD: CardDef = Printed::EssenceAnchor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 1)),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::All(&[
                Condition::TurnOf(Players::You),
                Condition::Compare(
                    Amount::Tally(Players::You, Tally::CardsLeftGraveyard, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
            ]))
            .effect(&create_tokens(you(), &ZOMBIE_DRUID, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE_DRUID]);
