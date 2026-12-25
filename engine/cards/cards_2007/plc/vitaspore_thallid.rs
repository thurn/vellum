// Generated from the card store by `just card header`: notes go below the end marker.
//! Vitaspore Thallid {1}{G}
//! Creature — Fungus, 1/1
//!
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
//! Sacrifice a Saproling: Target creature gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 8f53ee3a3bf6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vitaspore Thallid
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef =
    Printed::VitasporeThallid
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
                .effect(&create_tokens(you(), &SAPROLING, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
                Subtype::Saproling,
            ))]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
        ])
        .card()
        .creating(&[&SAPROLING]);
