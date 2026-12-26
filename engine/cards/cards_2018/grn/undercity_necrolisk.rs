// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Necrolisk {3}{B}
//! Creature — Zombie Lizard, 3/3
//!
//! {1}, Sacrifice another creature: Put a +1/+1 counter on this creature. It gains menace until end
//! of turn. Activate only as a sorcery. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread 5c6448b6454f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercityNecrolisk
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .as_a_sorcery()
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        modify(
            this(),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
