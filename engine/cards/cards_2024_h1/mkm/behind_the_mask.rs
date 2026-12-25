// Generated from the card store by `just card header`: notes go below the end marker.
//! Behind the Mask {U}
//! Instant
//!
//! As an additional cost to cast this spell, you may collect evidence 6. (Exile cards with total
//! mana value 6 or greater from your graveyard.)
//! Until end of turn, target artifact or creature becomes an artifact creature with base power and
//! toughness 4/3. If evidence was collected, it has base power and toughness 1/1 until end of turn
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_CREATURE: TargetSpec =
    TargetSpec::permanent(Filter::Types(Types::ARTIFACT.union(Types::CREATURE)));

pub static CARD: CardDef = Printed::BehindTheMask
    .abilities(&[Ability::spell()
        .target(&ARTIFACT_OR_CREATURE)
        .effect(&if_else(
            Condition::Paid(CastingKind::Evidence),
            &modify(
                target(),
                &[
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                ],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(3)),
                ],
                Duration::EndOfTurn,
            ),
        ))])
    .casting(&[CastingOption::Evidence(6)])
    .card();
