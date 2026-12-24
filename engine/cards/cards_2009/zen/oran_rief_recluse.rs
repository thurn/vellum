// Generated from the card store by `just card header`: notes go below the end marker.
//! Oran-Rief Recluse {2}{G}
//! Creature — Spider, 1/3
//!
//! Kicker {2}{G} (You may pay an additional {2}{G} as you cast this spell.)
//! Reach (This creature can block creatures with flying.)
//! When this creature enters, if it was kicked, destroy target creature with flying.
// End of the generated card header.
// Provisional (unread ff6d3ddac252, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OranRiefRecluse
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
