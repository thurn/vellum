// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Farmer {1}{G}
//! Creature — Elf, 0/2
//!
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
//! Sacrifice a Saproling: You gain 2 life.
// End of the generated card header.
// Provisional (unread d7b9fa45f9a9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elvish Farmer
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef =
    Printed::ElvishFarmer
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
                .effect(&create_tokens(you(), &SAPROLING, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
                Subtype::Saproling,
            ))]))
            .effect(&gain_life(you(), 2)),
        ])
        .card()
        .creating(&[&SAPROLING]);
