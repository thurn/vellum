// Generated from the card store by `just card header`: notes go below the end marker.
//! Advanced Reconstruction {3}{R}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! At the beginning of your first main phase, mill a card, then exile a card from your graveyard at
//! random. You may play the exiled card this turn.
//! {1}{R}: Level 2
//! Whenever one or more cards leave your graveyard, this Class deals 2 damage to each opponent.
//! {1}{R}: Level 3
//! Spells you cast from anywhere other than your hand cost {2} less to cast.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAST_ELSEWHERE: Filter = Filter::AnyOf(&[
    Filter::InZone(Zone::Graveyard),
    Filter::InZone(Zone::Exile),
    Filter::InZone(Zone::Library),
    Filter::InZone(Zone::Command),
    Filter::InZone(Zone::Outside),
]);

pub static CARD: CardDef = Printed::AdvancedReconstruction
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                mill(you(), 1),
                choose_at_random(graveyard_of(&Players::You)),
                exile(those()),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ]),
        ),
        Ability::level(2, Cost::mana(mana("{1}{R}"))),
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .at_class_level(2)
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        }),
        Ability::level(3, Cost::mana(mana("{1}{R}"))),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            CAST_ELSEWHERE,
            SpellCost::Less(2),
        ))
        .at_class_level(3),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLASS: &str = Card::AdvancedReconstruction;

    pub const SCENARIOS: &[Scenario] = &[
        // The graveyard is empty, so the milled card is the one exiled, and it may be played.
        Scenario::new("Advanced Reconstruction exiles the milled card to be played")
            .at(3, P0, TurnStep::Upkeep)
            .battlefield(P0, &[CLASS])
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                ME.passes(),
                ME.has(Zone::Exile, Card::Island, 1),
                ME.plays(Card::Island),
                ME.has(Zone::Battlefield, Card::Island, 1),
            ]),
    ];
}
