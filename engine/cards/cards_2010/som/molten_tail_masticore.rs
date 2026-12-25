// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten-Tail Masticore {4}
//! Artifact Creature — Masticore, 4/4
//!
//! At the beginning of your upkeep, sacrifice this creature unless you discard a card.
//! {4}, Exile a creature card from your graveyard: This creature deals 4 damage to any target.
//! {2}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 3f57f02c2ad8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenTailMasticore
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::discard(Filter::Any)]),
        )),
        Ability::activated(Cost::of(
            mana("{4}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(4)),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&regenerate(this())),
    ])
    .card();
