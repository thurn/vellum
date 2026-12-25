// Generated from the card store by `just card header`: notes go below the end marker.
//! Disturbed Slumber {1}{G}
//! Instant
//!
//! Until end of turn, target land you control becomes a 4/4 Dinosaur creature with reach and haste.
//! It's still a land. It must be blocked this turn if able.
// End of the generated card header.
// Provisional (unread cf0c11b4f81b, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisturbedSlumber
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddKeywords(Keywords::REACH.union(Keywords::HASTE)),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Dinosaur),
                ],
                Duration::EndOfTurn,
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustBeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
