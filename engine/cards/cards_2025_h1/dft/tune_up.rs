// Generated from the card store by `just card header`: notes go below the end marker.
//! Tune Up {3}{W}
//! Sorcery
//!
//! Return target artifact card from your graveyard to the battlefield. If it's a Vehicle, it
//! becomes an artifact creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuneUp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            if_then(
                Condition::Is(those(), Filter::Subtype(Subtype::Vehicle)),
                &modify(
                    those(),
                    &[Modification::AddTypes(
                        Types::ARTIFACT.union(Types::CREATURE),
                    )],
                    Duration::Indefinite,
                ),
            ),
        ]))])
    .card();
