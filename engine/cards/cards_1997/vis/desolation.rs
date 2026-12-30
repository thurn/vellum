// Generated from the card store by `just card header`: notes go below the end marker.
//! Desolation {1}{B}{B}
//! Enchantment
//!
//! At the beginning of each end step, each player who tapped a land for mana this turn sacrifices a
//! land of their choice. This enchantment deals 2 damage to each player who sacrificed a Plains
//! this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each player who tapped a land for mana this turn".
const TAPPED_A_LAND: Players = Players::Who(
    &Players::EachPlayer,
    &Condition::Compare(
        Amount::Tally(Players::You, Tally::LandsTappedForMana, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
);

/// "Each player who sacrificed a Plains this way".
const LOST_A_PLAINS: Players = Players::Who(
    &Players::EachPlayer,
    &Condition::Compare(
        Amount::SacrificedMatching(&Filter::All(&[
            Filter::Subtype(Subtype::Plains),
            Filter::Whose(&Players::You),
        ])),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
);

pub static CARD: CardDef = Printed::Desolation
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&sequence(
            &[
                sacrifice_chosen(TAPPED_A_LAND, Filter::Types(Types::LAND), 1),
                deal_damage_to(LOST_A_PLAINS, 2),
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DESOLATION: &str = Card::Desolation;
    const PLAINS: &str = Card::Plains;
    const SWAMP: &str = Card::Swamp;
    const BOLT: &str = Card::LightningBolt;
    const SWORDS: &str = Card::SwordsToPlowshares;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A land tapped for no mana was still tapped for mana")
            .interaction(&[Card::GaeasCradle])
            .battlefield(P0, &[DESOLATION, Card::GaeasCradle])
            .actions(&[
                ME.activates(Card::GaeasCradle, 0),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Card::GaeasCradle, 0),
            ]),
        Scenario::new("Lands tapped to cast it count, and only their controller sacrifices one")
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
            .battlefield(P1, &[PLAINS])
            .hand(P0, &[DESOLATION])
            .actions(&[
                ME.casts(DESOLATION),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(SWAMP, 2),
                ME.life(20),
                THEM.controls(PLAINS, 1),
                THEM.life(20),
            ]),
        Scenario::new("Each player who sacrificed a Plains is dealt 2 damage")
            .interaction(&[SWORDS, BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[DESOLATION, Card::Mountain, Prop::Vanilla])
            .battlefield(P1, &[PLAINS])
            .hand(P0, &[BOLT])
            .hand(P1, &[SWORDS])
            .actions(&[
                THEM.casts(SWORDS),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.life(22),
                THEM.life(17),
                advance_to(2, TurnStep::End),
                Resolve,
                ME.controls(Card::Mountain, 0),
                ME.life(22),
                THEM.controls(PLAINS, 0),
                THEM.life(15),
            ]),
    ];
}
