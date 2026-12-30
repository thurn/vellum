// Generated from the card store by `just card header`: notes go below the end marker.
//! Sydri, Galvanic Genius {W}{U}{B}
//! Legendary Creature — Human Artificer, 2/2
//!
//! {U}: Target noncreature artifact becomes an artifact creature with power and toughness each
//! equal to its mana value until end of turn.
//! {W}{B}: Target artifact creature gains deathtouch and lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SydriGalvanicGenius
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}")))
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
                    Modification::SetBasePt(
                        &Amount::ManaValue(target()),
                        &Amount::ManaValue(target()),
                    ),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                ],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{W}{B}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
