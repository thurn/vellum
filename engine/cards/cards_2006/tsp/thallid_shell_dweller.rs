// Generated from the card store by `just card header`: notes go below the end marker.
//! Thallid Shell-Dweller {1}{G}
//! Creature — Fungus, 0/5
//!
//! Defender
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (unread 7296948e1ef1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thallid Shell-Dweller
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef =
    Printed::ThallidShellDweller
        .keywords(Keywords::DEFENDER)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
                .effect(&create_tokens(you(), &SAPROLING, 1)),
        ])
        .card()
        .creating(&[&SAPROLING]);
