// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Uprising {1}{G}
//! Instant
//!
//! Target land you control becomes a 4/4 Elemental creature with haste until end of turn. It's
//! still a land. It must be blocked this turn if able.
// End of the generated card header.
// Provisional (unread 920d4d8c84ee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElementalUprising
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
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Elemental),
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
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
