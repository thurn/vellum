// Generated from the card store by `just card header`: notes go below the end marker.
//! Contaminant Grafter {4}{G}
//! Creature — Phyrexian Druid, 5/5
//!
//! Trample, toxic 1
//! Whenever one or more creatures you control deal combat damage to one or more players,
//! proliferate.
//! Corrupted — At the beginning of your end step, if an opponent has three or more poison counters,
//! draw a card, then you may put a land card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

const YOUR_CREATURES: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::ContaminantGrafter
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::toxic(1),
        Ability::triggered(&Trigger::combat_damage_to_players_together(
            Players::EachPlayer,
            &YOUR_CREATURES,
        ))
        .effect(&Effect::Proliferate),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&CORRUPTED)
            .effect(&sequence(&[
                draw(you(), 1),
                sequence(&[
                    may_choose_hidden(
                        you(),
                        cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]),
            ]))
            .corrupted(),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GRAFTER: &str = Card::ContaminantGrafter;

    const fn at(defender: Player) -> Action {
        ME.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    const fn poisoned(count: u8) -> Counters {
        Counters {
            kind: CounterKind::Poison,
            count,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("damage to two opponents at once proliferates once")
            .seats(3)
            .battlefield(P0, &[GRAFTER, Prop::Vanilla])
            .battlefield(P1, &[])
            .battlefield(P2, &[])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GRAFTER),
                at(THEM),
                ME.attacks_with(Prop::Vanilla),
                at(Player(P2)),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
            ]),
        Scenario::new("two opponents with two poison counters each don't corrupt")
            .seats(3)
            .battlefield(P0, &[GRAFTER])
            .player_counters(P1, &[poisoned(2)])
            .player_counters(P2, &[poisoned(2)])
            .at(1, P0, TurnStep::PostcombatMain)
            .actions(&[advance_to(1, TurnStep::End), stack(0)]),
        Scenario::new("one opponent with three poison counters corrupts")
            .seats(3)
            .battlefield(P0, &[GRAFTER])
            .player_counters(P1, &[poisoned(2)])
            .player_counters(P2, &[poisoned(3)])
            .at(1, P0, TurnStep::PostcombatMain)
            .actions(&[advance_to(1, TurnStep::End), stack(1)]),
        Scenario::new("a first strike step and the normal step each proliferate")
            .interaction(&[Card::WhiteKnight])
            .battlefield(P0, &[GRAFTER, Card::WhiteKnight])
            .battlefield(P1, &[])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GRAFTER),
                ME.attacks_with(Card::WhiteKnight),
                advance_to(1, TurnStep::FirstStrikeDamage),
                stack(1),
                Resolve,
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
            ]),
    ];
}
