// Generated from the card store by `just card header`: notes go below the end marker.
//! Rick, Steadfast Leader {2}{W}{W}
//! Legendary Creature — Human Soldier, 3/4
//!
//! As Rick enters, choose two abilities from among first strike, vigilance, and lifelink.
//! Humans you control have each of the chosen abilities.
//! As long as you control four or more Humans, Humans you control get +2/+2.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ABILITIES: [Keywords; 3] = [
    Keywords::FIRST_STRIKE,
    Keywords::VIGILANCE,
    Keywords::LIFELINK,
];

const HUMANS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Human),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::RickSteadfastLeader
    .abilities(&[
        Ability::replacing(&Replacement::choose_keywords_as_enters(&ABILITIES, 2)),
        Ability::static_ability(&LayerSpec {
            affected: HUMANS,
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::Keywords,
                set: false,
            }],
        }),
        Ability::static_ability(&LayerSpec {
            affected: HUMANS,
            condition: Some(Condition::Compare(
                Amount::Count(&HUMANS),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RICK: &str = Card::RickSteadfastLeader;
    const HUMAN: &str = Card::EliteVanguard;

    // The numbers of the chosen keywords: first strike 0, vigilance 10, lifelink 12.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Humans have lifelink and vigilance, and +2/+2 with four of them")
                .interaction(&[HUMAN])
                .battlefield(
                    P0,
                    &[
                        HUMAN,
                        HUMAN,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[RICK, HUMAN])
                .actions(&[
                    ME.casts(RICK),
                    Resolve,
                    ME.chooses_number(10),
                    ME.chooses_number(12),
                    ME.pt(RICK, 3, 4),
                    ME.done_attacking(),
                    advance_to(3, TurnStep::PrecombatMain),
                    ME.casts(HUMAN),
                    Resolve,
                    ME.pt(HUMAN, 4, 3),
                    ME.pt(RICK, 5, 6),
                    advance_to(3, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(RICK),
                    ME.done_attacking(),
                    ME.tapped(RICK, 0),
                    advance_to(3, TurnStep::PostcombatMain),
                    ME.life(25),
                ]),
        ];
}
