// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychotrope Thallid {2}{G}
//! Creature — Fungus, 1/1
//!
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
//! {1}, Sacrifice a Saproling: Draw a card.
// End of the generated card header.
// Provisional (unread ab938de1923b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Psychotrope Thallid
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef =
    Printed::PsychotropeThallid
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
                .effect(&create_tokens(you(), &SAPROLING, 1)),
            Ability::activated(Cost::of(
                mana("{1}"),
                &[CostPart::sacrifice(Filter::Subtype(Subtype::Saproling))],
            ))
            .effect(&draw(you(), 1)),
        ])
        .card()
        .creating(&[&SAPROLING]);
