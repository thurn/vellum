// Generated from the card store by `just card header`: notes go below the end marker.
//! Veil of Assimilation {1}{W}
//! Artifact
//!
//! Whenever this artifact or another artifact you control enters, target creature you control gets
//! +1/+1 and gains vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 6804046dddc4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::VeilOfAssimilation
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        ))])
    .card();
