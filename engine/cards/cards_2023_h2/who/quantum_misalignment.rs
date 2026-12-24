// Generated from the card store by `just card header`: notes go below the end marker.
//! Quantum Misalignment {4}{U}
//! Sorcery
//!
//! Create a token that's a copy of target creature you control, except it isn't legendary.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread ec44c62c0a6b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuantumMisalignment
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&create_copy_except(you(), target(), ExceptIx::new(0))),
        Ability::rebound(),
    ])
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();
