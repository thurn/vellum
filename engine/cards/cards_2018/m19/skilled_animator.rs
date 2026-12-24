// Generated from the card store by `just card header`: notes go below the end marker.
//! Skilled Animator {2}{U}
//! Creature — Human Artificer, 1/3
//!
//! When this creature enters, target artifact you control becomes an artifact creature with base
//! power and toughness 5/5 for as long as this creature remains on the battlefield.
// End of the generated card header.
// Provisional (unread 17a4a00ef44e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkilledAnimator
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
            ],
            Duration::WhileSource(SourceBound::REMAINS),
        ))])
    .card();
