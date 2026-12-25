// Generated from the card store by `just card header`: notes go below the end marker.
//! Brave the Wilds {G}
//! Sorcery
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! If this spell was bargained, target land you control becomes a 3/3 Elemental creature with haste
//! that's still a land.
//! Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BraveTheWilds
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            )
            .if_paid(CastingKind::Bargain),
        )
        .effect(&sequence(&[
            if_then(
                Condition::Paid(CastingKind::Bargain),
                &modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                        Modification::AddKeywords(Keywords::HASTE),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::Indefinite,
                ),
            ),
            search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        ]))])
    .casting(&[CastingOption::Bargain])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
