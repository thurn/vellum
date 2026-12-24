// Generated from the card store by `just card header`: notes go below the end marker.
//! Predator, Flagship {5}
//! Legendary Artifact
//!
//! {2}: Target creature gains flying until end of turn.
//! {5}, {T}: Destroy target creature with flying.
// End of the generated card header.
// Provisional (unread 38cdaf772428, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredatorFlagship
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
