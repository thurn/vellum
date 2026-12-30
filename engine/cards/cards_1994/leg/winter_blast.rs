// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter Blast {X}{G}
//! Sorcery
//!
//! Tap X target creatures. Winter Blast deals 2 damage to each of those creatures with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WinterBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(matching(&target(), Filter::Keywords(Keywords::FLYING))),
                amount: Amount::Fixed(2),
            },
        ]))])
    .card();
