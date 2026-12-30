// Generated from the card store by `just card header`: notes go below the end marker.
//! Excavator {2}
//! Artifact
//!
//! {T}, Sacrifice a basic land: Target creature gains landwalk of each of the land types of the
//! sacrificed land until end of turn. (It can't be blocked as long as defending player controls a
//! land of any of those types.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The sacrificed land", as it last was on the battlefield.
const LAND: Objects = Objects::Paid(CostAction::Sacrifice);

// GAP: granting landwalk of a nonbasic land type (Keywords has only the five basic walks), should
// the sacrificed basic land also have such a type.
pub static CARD: CardDef = Printed::Excavator
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ])),
    ]))
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        if_then(
            Condition::Is(LAND, Filter::Subtype(Subtype::Plains)),
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::PLAINSWALK)],
                Duration::EndOfTurn,
            ),
        ),
        if_then(
            Condition::Is(LAND, Filter::Subtype(Subtype::Island)),
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::ISLANDWALK)],
                Duration::EndOfTurn,
            ),
        ),
        if_then(
            Condition::Is(LAND, Filter::Subtype(Subtype::Swamp)),
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::SWAMPWALK)],
                Duration::EndOfTurn,
            ),
        ),
        if_then(
            Condition::Is(LAND, Filter::Subtype(Subtype::Mountain)),
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::MOUNTAINWALK)],
                Duration::EndOfTurn,
            ),
        ),
        if_then(
            Condition::Is(LAND, Filter::Subtype(Subtype::Forest)),
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::FORESTWALK)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
