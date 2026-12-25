// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Revolution {3}{R}
//! Sorcery
//!
//! Chandra's Revolution deals 4 damage to target creature. Tap target land. That land doesn't untap
//! during its controller's next untap step.
// End of the generated card header.
// Provisional (unread bfc69c9329b0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChandrasRevolution
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::LAND)),
        ])
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            Effect::Tap(nth_target(1)),
            skip_next_untap(nth_target(1)),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Land)),
        (2, Reference::It),
    ])])
    .card();
