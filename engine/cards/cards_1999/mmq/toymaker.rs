// Generated from the card store by `just card header`: notes go below the end marker.
//! Toymaker {2}
//! Artifact Creature — Spellshaper, 1/1
//!
//! {1}, {T}, Discard a card: Target noncreature artifact becomes an artifact creature with power
//! and toughness each equal to its mana value until end of turn. (It retains its abilities.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Toymaker
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ]),
    ))
    .effect(&modify(
        target(),
        &[
            Modification::SetBasePt(&Amount::ManaValue(target()), &Amount::ManaValue(target())),
            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
        ],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
