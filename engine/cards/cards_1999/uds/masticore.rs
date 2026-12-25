// Generated from the card store by `just card header`: notes go below the end marker.
//! Masticore {4}
//! Artifact Creature — Masticore, 4/4
//!
//! At the beginning of your upkeep, sacrifice this creature unless you discard a card.
//! {2}: This creature deals 1 damage to target creature.
//! {2}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 2df75cd4a043, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Masticore
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::discard(Filter::Any)]),
        )),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&regenerate(this())),
    ])
    .card();
