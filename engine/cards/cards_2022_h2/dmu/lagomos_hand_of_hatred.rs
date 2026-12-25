// Generated from the card store by `just card header`: notes go below the end marker.
//! Lagomos, Hand of Hatred {1}{B}{R}
//! Legendary Creature — Human Shaman, 1/3
//!
//! At the beginning of combat on your turn, create a 2/1 red Elemental creature token with trample
//! and haste. Sacrifice it at the beginning of the next end step.
//! {T}: Search your library for a card, put it into your hand, then shuffle. Activate only if five
//! or more creatures died this turn.
// End of the generated card header.
// Provisional (unread da22d42691d3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lagomos, Hand of Hatred
static ELEMENTAL: CardDef = Token::ElementalTokenR
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();

pub static CARD: CardDef = Printed::LagomosHandOfHatred
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[create_tokens(you(), &ELEMENTAL, 1), delay_with(2, those())]),
        ),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ))
            .effect(&search(you(), Filter::Any, Found::ItToHand)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
