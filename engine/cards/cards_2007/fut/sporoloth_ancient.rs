// Generated from the card store by `just card header`: notes go below the end marker.
//! Sporoloth Ancient {3}{G}{G}
//! Creature — Fungus, 4/4
//!
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Creatures you control have "Remove two spore counters from this creature: Create a 1/1 green
//! Saproling creature token."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thallid
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef =
    Printed::SporolothAncient
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::static_ability(&LayerSpec {
                affected: permanents(creature_you_control()),
                condition: None,
                modifications: &[Modification::grant(0)],
            }),
        ])
        .grants(&[
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 2)]))
                .effect(&create_tokens(you(), &SAPROLING, 1)),
        ])
        .card()
        .creating(&[&SAPROLING]);
