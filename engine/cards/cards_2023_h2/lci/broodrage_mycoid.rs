// Generated from the card store by `just card header`: notes go below the end marker.
//! Broodrage Mycoid {3}{B}
//! Creature — Fungus, 4/3
//!
//! At the beginning of your end step, if you descended this turn, create a 1/1 black Fungus
//! creature token with "This token can't block." (You descended if a permanent card was put into
//! your graveyard from anywhere.)
// End of the generated card header.
// Provisional (unread 21f254815b8d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Broodrage Mycoid
static FUNGUS: CardDef = Token::FungusToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::BroodrageMycoid
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::Descended, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &FUNGUS, 1)),
    ])
    .card()
    .creating(&[&FUNGUS]);
