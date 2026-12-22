// Generated from the card store by `just card header`: notes go below the end marker.
//! Shinka, the Bloodsoaked Keep
//! Legendary Land
//!
//! {T}: Add {R}.
//! {R}, {T}: Target legendary creature gains first strike until end of turn.
// End of the generated card header.
// Phase draft d3580ea558f6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShinkaTheBloodsoakedKeep
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
