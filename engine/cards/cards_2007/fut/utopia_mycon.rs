// Generated from the card store by `just card header`: notes go below the end marker.
//! Utopia Mycon {G}
//! Creature — Fungus, 0/2
//!
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
//! Sacrifice a Saproling: Add one mana of any color.
// End of the generated card header.
// Provisional (unread ea76c4071561, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Utopia Mycon
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef =
    Printed::UtopiaMycon
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
                .effect(&create_tokens(you(), &SAPROLING, 1)),
            Ability::mana(
                Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Saproling))]),
                ManaSet::any_color(1),
            ),
        ])
        .card()
        .creating(&[&SAPROLING]);
