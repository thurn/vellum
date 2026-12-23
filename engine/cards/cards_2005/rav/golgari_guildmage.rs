// Generated from the card store by `just card header`: notes go below the end marker.
//! Golgari Guildmage {B/G}{B/G}
//! Creature — Elf Shaman, 2/2
//!
//! {4}{B}, Sacrifice a creature: Return target creature card from your graveyard to your hand.
//! {4}{G}: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Phase draft 44e77307d731: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GolgariGuildmage
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{4}{B}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target())),
        Ability::activated(Cost::mana(mana("{4}{G}")))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
