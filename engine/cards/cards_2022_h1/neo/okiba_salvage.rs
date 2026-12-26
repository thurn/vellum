// Generated from the card store by `just card header`: notes go below the end marker.
//! Okiba Salvage {4}{B}
//! Sorcery
//!
//! Return target creature or Vehicle card from your graveyard to the battlefield. Then put two
//! +1/+1 counters on that permanent if you control an artifact and an enchantment.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OkibaSalvage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                Filter::All(&[
                    Filter::Subtype(Subtype::Vehicle),
                    Filter::Whose(&Players::You),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            if_then(
                Condition::All(&[
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ENCHANTMENT),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                ]),
                &add_counters(those(), CounterKind::PlusOne, 2),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
