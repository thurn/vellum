// Generated from the card store by `just card header`: notes go below the end marker.
//! Twisted Justice {4}{U}{B}
//! Sorcery
//!
//! Target player sacrifices a creature of their choice. You draw cards equal to that creature's
//! power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwistedJustice
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
            Effect::Draw {
                player: you(),
                count: Amount::Power(Objects::Sacrificed),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .says_you()
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
