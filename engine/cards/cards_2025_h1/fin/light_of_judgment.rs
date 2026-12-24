// Generated from the card store by `just card header`: notes go below the end marker.
//! Light of Judgment {4}{R}
//! Instant
//!
//! Light of Judgment deals 6 damage to target creature. Destroy up to one Equipment attached to
//! that creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightOfJudgment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            may_choose(
                you(),
                permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::AttachedTo(&target()),
                ])),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Graveyard, Place::None),
            ),
            destroy(those()),
        ]))])
    .card();
