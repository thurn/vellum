// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror of the Forebears {2}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! {1}: Until end of turn, this artifact becomes a copy of target creature you control of the
//! chosen type, except it's an artifact in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorOfTheForebears
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]),
            ))
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
