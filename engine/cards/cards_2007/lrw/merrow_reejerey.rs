// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Reejerey {2}{U}
//! Creature — Merfolk Soldier, 2/2
//!
//! Other Merfolk creatures you control get +1/+1.
//! Whenever you cast a Merfolk spell, you may tap or untap target permanent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerrowReejerey
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Merfolk),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Merfolk),
        ))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&may(
            you(),
            &if_else(
                Condition::Is(target(), Filter::Tapped),
                &Effect::Untap(target()),
                &Effect::Tap(target()),
            ),
        )),
    ])
    .card();
