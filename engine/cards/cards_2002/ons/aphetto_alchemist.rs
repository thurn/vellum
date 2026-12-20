// Generated from the card store by `just card header`: notes go below the end marker.
//! Aphetto Alchemist {1}{U}
//! Creature — Human Wizard, 1/2
//!
//! {T}: Untap target artifact or creature.
//! Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft 7caa13e840cd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AphettoAlchemist
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&Effect::Untap(target()))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}")))])
    .card();
