// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidetsugu Consumes All {1}{B}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Destroy each nonland permanent with mana value 1 or less.
//! II — Exile all graveyards.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Vessel of the All-Consuming
//! Enchantment Creature — Ogre Shaman, 3/3
//!
//! Trample
//! Whenever this creature deals damage, put a +1/+1 counter on it.
//! Whenever this creature deals damage to a player, if it has dealt 10 or more damage to that
//! player this turn, they lose the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, Subject};

pub static CARD: CardDef = card_with_shape(
    Card::HidetsuguConsumesAll,
    PrintedShape::HidetsuguConsumesAll,
    &[
        Printed::HidetsuguConsumesAll.abilities(&[
            Ability::chapter(1).effect(&destroy(permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                mana_value_at_most(1),
            ])))),
            Ability::chapter(2).effect(&exile(Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::Any,
            })),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::VesselOfTheAllConsuming
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::triggered(&Trigger::deals_in_all(Subject::This, Dealing::Any))
                    .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
                Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER)
                    .only_if(&Condition::Compare(
                        Amount::DamageDealtByThisToPlayerThisTurn(Players::ThatPlayer),
                        Comparison::AtLeast,
                        Amount::Fixed(10),
                    ))
                    .effect(&lose_game(Players::ThatPlayer)),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGA: &str = Card::HidetsuguConsumesAll;
    const VESSEL: &str = "Vessel of the All-Consuming";
    const STROBE: &str = Card::AssaultStrobe;

    pub const SCENARIOS: &[Scenario] = &[
        // 5 first-strike damage, a counter, then 6: neither is 10, and together they are 11.
        Scenario::new("Vessel of the All-Consuming adds up the damage of a turn")
            .interaction(&[STROBE])
            .life(P1, 40)
            .permanents(
                P0,
                &[
                    Permanent::new(SAGA)
                        .transformed()
                        .counters(CounterKind::PlusOne, 2),
                    Permanent::new(Card::Mountain),
                ],
            )
            .hand(P0, &[STROBE])
            .actions(&[
                ME.casts(STROBE),
                ME.attacks_with(VESSEL),
                advance_to(1, TurnStep::FirstStrikeDamage),
                THEM.life(35),
                Resolve,
                ME.counters(VESSEL, CounterKind::PlusOne, 3),
                ME.passes(),
                THEM.life(29),
                // The counter goes on the stack last, so it resolves first.
                Action::order_trigger(P0, VESSEL, 1),
                Resolve,
                Resolve,
                wins(ME),
            ]),
        // 8 damage in one turn and 9 in a later one are 17 together, which no turn dealt.
        Scenario::new("Vessel of the All-Consuming counts the damage of one turn alone")
            .life(P1, 40)
            .permanents(
                P0,
                &[Permanent::new(SAGA)
                    .transformed()
                    .counters(CounterKind::PlusOne, 5)],
            )
            .library(P0, &[Card::Mountain; 3])
            .library(P1, &[Card::Mountain; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VESSEL),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(32),
                stack(1),
                Resolve,
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(VESSEL),
                advance_to(3, TurnStep::CombatDamage),
                THEM.life(23),
                stack(1),
                Resolve,
                ME.counters(VESSEL, CounterKind::PlusOne, 7),
            ]),
        Scenario::new("Hidetsugu Consumes All exiles all graveyards and returns transformed")
            .interaction(&[Card::Unsummon, Card::Murder])
            .permanents(P0, &[Permanent::new(SAGA).counters(CounterKind::Lore, 1)])
            .graveyard(P0, &[Card::Unsummon])
            .graveyard(P1, &[Card::Murder])
            .library(P0, &[Card::Mountain; 4])
            .library(P1, &[Card::Mountain; 4])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.has(Zone::Exile, Card::Unsummon, 1),
                THEM.has(Zone::Exile, Card::Murder, 1),
                advance_to(5, TurnStep::PrecombatMain),
                Resolve,
                ME.controls(VESSEL, 1),
                ME.pt(VESSEL, 3, 3),
            ]),
    ];
}
