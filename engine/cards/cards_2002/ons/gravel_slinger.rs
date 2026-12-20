// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravel Slinger {3}{W}
//! Creature — Human Soldier, 1/3
//!
//! {T}: This creature deals 1 damage to target attacking or blocking creature.
//! Morph {1}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft 6c5e54d9d72d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravelSlinger
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{1}{W}")))])
    .card();
