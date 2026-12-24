// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutant Chain Reaction {2}{G}
//! Sorcery
//!
//! Destroy up to one target artifact, enchantment, or creature with flying. Create a Mutagen token.
//! (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature.
//! Activate only as a sorcery.")
// End of the generated card header.
// Provisional (unread 04ef4127e56a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::MutantChainReaction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(you(), &MUTAGEN, 1),
        ]))])
    .card()
    .creating(&[&MUTAGEN]);
