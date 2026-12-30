// Generated from the card store by `just card header`: notes go below the end marker.
//! Echo Storm {3}{U}{U}
//! Sorcery
//!
//! When you cast this spell, copy it for each time you've cast your commander from the command zone
//! this game. You may choose new targets for the copies.
//! Create a token that's a copy of target artifact.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoStorm
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&copy_spell_times(this(), Amount::CommanderCasts(Players::You))),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&create_copy(you(), target())),
    ])
    .card();
