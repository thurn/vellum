// Generated from the card store by `just card header`: notes go below the end marker.
//! Papalymo Totolymo {W}{B}
//! Legendary Creature — Dwarf Wizard, 1/2
//!
//! Whenever you cast a noncreature spell, Papalymo Totolymo deals 1 damage to each opponent and you
//! gain 1 life.
//! {4}, {T}, Sacrifice Papalymo Totolymo: Each opponent who lost life this turn sacrifices a
//! creature with the greatest power among creatures they control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each opponent who lost life this turn".
const OPPONENTS_WHO_LOST_LIFE: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::LostLifeThisTurn(Players::You),
);

pub static CARD: CardDef = Printed::PapalymoTotolymo
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &sacrifice_chosen(
                OPPONENTS_WHO_LOST_LIFE,
                Filter::All(&[
                    creature(),
                    Filter::GreatestOfController(Stat::Power, Types::CREATURE),
                ]),
                1,
            ),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn at(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    const PAPALYMO: &str = Card::PapalymoTotolymo;
    const BEARS: &str = Prop::GreenCreature;
    const ELK: &str = Prop::Vanilla;
    const WOLF: &str = Prop::GreenWhiteCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Of the three creatures of the opponent who lost life, two share the greatest power.
        Scenario::new("Only an opponent who lost life sacrifices, choosing among tied creatures")
            .seats(3)
            .battlefield(
                P0,
                &[
                    PAPALYMO,
                    Prop::Flier,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[BEARS, ELK, Prop::ColorlessCreature])
            .battlefield(P2, &[WOLF])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Flier),
                at(ME, THEM),
                ME.done_attacking(),
                ME.passes(),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
                ME.activates(PAPALYMO, 1),
                ME.controls(PAPALYMO, 0),
                Resolve,
                THEM.deciding(DecisionKind::ChooseObject, 2),
                THEM.chooses(DecisionKind::ChooseObject, ELK),
                THEM.controls(ELK, 0),
                THEM.controls(BEARS, 1),
                THEM.controls(Prop::ColorlessCreature, 1),
                Player(P2).controls(WOLF, 1),
            ]),
    ];
}
