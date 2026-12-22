// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Verdict {2}{W}
//! Instant
//!
//! Iron Verdict deals 5 damage to target tapped creature.
//! Foretell {W} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Phase draft cc8d44722c1e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronVerdict
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            }),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{W}"))])
    .card();
