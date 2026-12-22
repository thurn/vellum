// Generated from the card store by `just card header`: notes go below the end marker.
//! Demon Bolt {2}{R}
//! Instant
//!
//! Demon Bolt deals 4 damage to target creature or planeswalker.
//! Foretell {R} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Phase draft 72848e21d7a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonBolt
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{R}"))])
    .card();
