// Generated from the card store by `just card header`: notes go below the end marker.
//! Sporesower Thallid {2}{G}{G}
//! Creature — Fungus, 4/4
//!
//! At the beginning of your upkeep, put a spore counter on each Fungus you control.
//! Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (unread 879d72d8be16, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sporesower Thallid
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SporesowerThallid
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Fungus),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::Spore,
            1,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
            .effect(&create_tokens(you(), &SAPROLING, 1)),
    ])
    .card()
    .creating(&[&SAPROLING]);
