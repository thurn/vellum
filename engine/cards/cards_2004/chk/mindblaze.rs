// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindblaze {5}{R}
//! Sorcery
//!
//! Choose a nonland card name and a number greater than 0. Target player reveals their library. If
//! that library contains exactly the chosen number of cards with the chosen name, Mindblaze deals 8
//! damage to that player. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));
const NAMED: Filter = Filter::Chosen(ChosenKind::CardName);
const THEIR_LIBRARY: Objects = library_of(&target_player());

pub static CARD: CardDef = Printed::Mindblaze
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_name_among(you(), &NONLAND),
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Number {
                    min: 1,
                    max: u8::MAX,
                },
                among: None,
            },
            reveal(THEIR_LIBRARY),
            if_then(
                Condition::Compare(
                    Amount::Count(&Objects::Matching(&THEIR_LIBRARY, NAMED)),
                    Comparison::Equal,
                    Amount::ChosenNumber,
                ),
                &deal_damage_to(target_player(), 8),
            ),
            shuffle(target_player()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MINDBLAZE: &str = Card::Mindblaze;
    const LANDS: &[&str] = &[Card::Mountain; 6];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Mindblaze deals 8 damage when the number is exact")
            .battlefield(P0, LANDS)
            .hand(P0, &[MINDBLAZE])
            .library(P1, &[Prop::Instant, Card::Island, Prop::Instant])
            .actions(&[
                ME.casts(MINDBLAZE),
                ME.targets_player(THEM),
                Resolve,
                ME.names(Prop::Instant),
                ME.chooses_number(2),
                THEM.life(12),
            ]),
        Scenario::new("Mindblaze deals nothing when the library has more than the number")
            .battlefield(P0, LANDS)
            .hand(P0, &[MINDBLAZE])
            .library(P1, &[Prop::Instant, Card::Island, Prop::Instant])
            .actions(&[
                ME.casts(MINDBLAZE),
                ME.targets_player(THEM),
                Resolve,
                ME.names(Prop::Instant),
                ME.chooses_number(1),
                THEM.life(20),
            ]),
    ];
}
