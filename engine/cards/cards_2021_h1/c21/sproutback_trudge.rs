// Generated from the card store by `just card header`: notes go below the end marker.
//! Sproutback Trudge {7}{G}{G}
//! Creature — Fungus Beast, 9/7
//!
//! This spell costs {X} less to cast, where X is the amount of life you gained this turn.
//! Trample
//! At the beginning of your end step, if you gained life this turn, you may cast this creature from
//! your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GAINED_LIFE: Condition = Condition::GainedLifeThisTurn(Players::You);

pub static CARD: CardDef = Printed::SproutbackTrudge
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Tally(
                Players::You,
                Tally::LifeGained,
                Span::ThisTurn,
            )),
        ))
        .on_the_stack()
        .where_x(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&GAINED_LIFE)
            .in_graveyard()
            .effect(&may_cast_on(you(), this(), &CastTerms::PLAIN)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRUDGE: &str = Card::SproutbackTrudge;
    const OUST: &str = Prop::Sorcery;
    const BEARS: &str = Prop::GreenCreature;
    const LANDS: [&str; 7] = [
        Card::Plains,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sproutback Trudge is cast from the graveyard with the life discount")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    BEARS,
                ],
            )
            .hand(P0, &[OUST])
            .graveyard(P0, &[TRUDGE])
            .actions(&[
                ME.casts(OUST),
                Resolve,
                ME.life(23),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, TRUDGE),
                Resolve,
                ME.controls(TRUDGE, 1),
            ]),
        Scenario::new("Without life gained, Sproutback Trudge stays in the graveyard")
            .battlefield(P0, &LANDS)
            .graveyard(P0, &[TRUDGE])
            .actions(&[
                advance_to(1, TurnStep::End),
                stack(0),
                ME.has(Zone::Graveyard, TRUDGE, 1),
            ]),
    ];
}
