// Generated from the card store by `just card header`: notes go below the end marker.
//! When We Were Young {3}{W}
//! Instant
//!
//! Up to two target creatures each get +2/+2 until end of turn. If you control an artifact and an
//! enchantment, those creatures also gain lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhenWeWereYoung
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::All(&[
                    Condition::Compare(
                        Amount::Count(&Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::All(&[
                                Filter::Types(Types::ARTIFACT),
                                Filter::Whose(&Players::You),
                                Filter::InZone(Zone::Battlefield),
                            ]),
                        }),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    Condition::Compare(
                        Amount::Count(&Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::All(&[
                                Filter::Types(Types::ENCHANTMENT),
                                Filter::Whose(&Players::You),
                                Filter::InZone(Zone::Battlefield),
                            ]),
                        }),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                ]),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
