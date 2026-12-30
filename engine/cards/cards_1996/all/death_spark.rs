// Generated from the card store by `just card header`: notes go below the end marker.
//! Death Spark {R}
//! Instant
//!
//! Death Spark deals 1 damage to any target.
//! At the beginning of your upkeep, if this card is in your graveyard with a creature card directly
//! above it, you may pay {1}. If you do, return this card to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BURIED: Condition =
    Condition::CardDirectlyAboveInGraveyard(Objects::This, &Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::DeathSpark
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&BURIED)
            .effect(&sequence(&[
                may_pay(you(), mana("{1}")),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const UPKEEP: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Mountain])
        .library(P0, &[Card::Swamp; 4])
        .library(P1, &[Card::Swamp; 4])
        .at(1, P1, TurnStep::End);

    pub const SCENARIOS: &[Scenario] = &[
        // Graveyards are listed top first.
        UPKEEP
            .titled("a creature card directly above it lets you pay to return it")
            .graveyard(P0, &[Prop::GreenCreature, Card::DeathSpark])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, Card::DeathSpark, 1),
            ]),
        UPKEEP
            .titled("a creature card further up doesn't count")
            .graveyard(P0, &[Prop::GreenCreature, Card::Swamp, Card::DeathSpark])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                ME.has(Zone::Graveyard, Card::DeathSpark, 1),
            ]),
    ];
}
