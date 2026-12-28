// Generated from the card store by `just card header`: notes go below the end marker.
//! Barbflare Gremlin {3}{R}
//! Creature — Gremlin, 3/2
//!
//! First strike, haste
//! Whenever a player taps a land for mana, if this creature is tapped, that player adds one mana of
//! any type that land produced. Then that land deals 1 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BarbflareGremlin
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[Ability::mana_change(&ManaChange::adds(
        Tapped::A(Filter::Types(Types::LAND)),
        Added::TypeProduced,
    ))
    .only_if(&Condition::Is(this(), Filter::Tapped))
    .effect(&damage_from(
        Objects::TriggeredOn,
        &Recipients::Players(Players::ThatPlayer),
        Amount::Fixed(1),
    ))])
    .card();
