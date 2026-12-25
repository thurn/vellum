// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeant Earth {1}{G}
//! Instant
//!
//! Target creature or land you control becomes a 4/4 Elemental creature with haste in addition to
//! its other types until end of turn. It must be blocked this turn if able.
// End of the generated card header.
// Provisional (unread a4c364b63d01, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengeantEarth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Elemental),
                ],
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
