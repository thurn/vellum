// Generated from the card store by `just card header`: notes go below the end marker.
//! Navigator's Compass {1}
//! Artifact
//!
//! When this artifact enters, you gain 3 life.
//! {T}: Until end of turn, target land you control becomes the basic land type of your choice in
//! addition to its other types.
// End of the generated card header.
// Provisional (unread bde3aca7159c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NavigatorsCompass
    .abilities(&[
        when_enters(&gain_life(you(), 3)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Chosen {
                    kind: ChosenKind::BasicLandType,
                    set: false,
                }],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
