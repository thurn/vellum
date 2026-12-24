// Generated from the card store by `just card header`: notes go below the end marker.
//! Savage Thallid {3}{G}{G}
//! Creature — Fungus, 5/2
//!
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
//! Sacrifice a Saproling: Regenerate target Fungus.
// End of the generated card header.
// Provisional (unread 0a73cc47d16a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Savage Thallid
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef =
    Printed::SavageThallid
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
                .effect(&create_tokens(you(), &SAPROLING, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
                Subtype::Saproling,
            ))]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Fungus),
            ))
            .effect(&regenerate(target())),
        ])
        .card()
        .creating(&[&SAPROLING]);
