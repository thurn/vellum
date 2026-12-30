// Generated from the card store by `just card header`: notes go below the end marker.
//! Lozhan, Dragons' Legacy {3}{U}{R}
//! Legendary Creature — Dragon Shaman, 4/2
//!
//! Flying
//! Whenever you cast an Adventure or Dragon spell, Lozhan deals damage equal to that spell's mana
//! value to any target that isn't a commander.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{SpecIx, TargetKind};

/// Any target that isn't a commander. The filter is read for permanents, so a player is one too.
static NOT_A_COMMANDER: TargetSpec = TargetSpec::one(
    TargetKind::PermanentOrPlayer,
    Filter::All(&[
        Filter::Types(
            Types::CREATURE
                .union(Types::PLANESWALKER)
                .union(Types::BATTLE),
        ),
        Filter::Not(&Filter::Commander),
    ]),
);

pub static CARD: CardDef = Printed::LozhanDragonsLegacy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Adventure),
            Filter::Subtype(Subtype::Dragon),
        ]),
    ))
    .target(&NOT_A_COMMANDER)
    .effect(&Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::ManaValue(Objects::TriggeredOn),
    })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .card();
