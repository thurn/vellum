// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert
//! Land — Desert
//!
//! {T}: Add {C}.
//! {T}: This land deals 1 damage to target attacking creature. Activate only during the end of
//! combat step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Desert
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::TAP)
            .only_if(&during(None, TurnPoint::Step(TurnStep::EndOfCombat)))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .card();
