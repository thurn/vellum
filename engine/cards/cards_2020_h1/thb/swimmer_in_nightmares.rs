// Generated from the card store by `just card header`: notes go below the end marker.
//! Swimmer in Nightmares {2}{U}
//! Creature — Nightmare Merfolk, 1/4
//!
//! This creature gets +3/+0 as long as there are ten or more cards in a single graveyard.
//! This creature can't be blocked as long as you control an Ashiok planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Ten cards in one graveyard, yours or an opponent's: the graveyards are not added up.
const TEN_IN_A_SINGLE_GRAVEYARD: Condition = Condition::Any(&[
    Condition::Compare(
        Amount::Count(&graveyard_of(&Players::You)),
        Comparison::AtLeast,
        Amount::Fixed(10),
    ),
    Condition::Compare(
        Amount::Most(
            Players::EachOpponent,
            &Amount::Count(&graveyard_of(&Players::You)),
        ),
        Comparison::AtLeast,
        Amount::Fixed(10),
    ),
]);

pub static CARD: CardDef = Printed::SwimmerInNightmares
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(TEN_IN_A_SINGLE_GRAVEYARD),
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Ashiok),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SWIMMER: &str = Card::SwimmerInNightmares;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ten cards in an opponent's graveyard grow Swimmer in Nightmares")
            .battlefield(P0, &[SWIMMER])
            .graveyard(P1, &[ISLAND; 10])
            .actions(&[ME.pt(SWIMMER, 4, 4)]),
        Scenario::new("Two graveyards of nine cards do not add up for Swimmer in Nightmares")
            .battlefield(P0, &[SWIMMER])
            .graveyard(P0, &[ISLAND; 9])
            .graveyard(P1, &[ISLAND; 9])
            .actions(&[ME.pt(SWIMMER, 1, 4)]),
    ];
}
