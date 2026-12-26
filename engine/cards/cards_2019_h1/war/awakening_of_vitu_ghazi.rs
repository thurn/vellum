// Generated from the card store by `just card header`: notes go below the end marker.
//! Awakening of Vitu-Ghazi {3}{G}{G}
//! Instant
//!
//! Put nine +1/+1 counters on target land you control. It becomes a legendary 0/0 Elemental
//! creature with haste named Vitu-Ghazi. It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AwakeningOfVituGhazi
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Fixed(9),
            },
            modify(
                target(),
                &[
                    Modification::AddSupertypes(Supertypes::LEGENDARY),
                    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Elemental),
                    Modification::SetName("Vitu-Ghazi"),
                ],
                Duration::Indefinite,
            ),
            modify(
                target(),
                &[Modification::AddTypes(Types::LAND)],
                Duration::Indefinite,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Land)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AWAKENING: &str = Card::AwakeningOfVituGhazi;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Awakening of Vitu-Ghazi makes a 9/9 creature of a land that stays one")
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[AWAKENING])
                .actions(&[
                    ME.casts(AWAKENING),
                    Resolve,
                    ME.pt(Card::Forest, 9, 9),
                    ME.counters(Card::Forest, CounterKind::PlusOne, 9),
                ]),
        ];
}
