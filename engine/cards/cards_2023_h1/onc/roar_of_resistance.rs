// Generated from the card store by `just card header`: notes go below the end marker.
//! Roar of Resistance {1}{R}
//! Enchantment
//!
//! Creature tokens you control have haste.
//! Whenever one or more creatures attack, you may pay {1}{R}. If you do, creatures attacking your
//! opponents and/or planeswalkers they control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoarOfResistance
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(
            &const { Trigger::attack_with(Players::EachPlayer, creature(), Declared::ANY) },
        )
        .effect(&sequence(&[
            may_pay(you(), mana("{1}{R}")),
            if_then(
                if_you_do(),
                &modify(
                    permanents(Filter::All(&[
                        creature(),
                        Filter::AttackingPlayerOrPlaneswalkers(&Players::EachOpponent),
                    ])),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_card::Seat;

    const ROAR: &str = Card::RoarOfResistance;
    const MOUNTAIN: &str = Card::Mountain;
    /// A 2/1, a 2/2 and a 3/3.
    const ELK: &str = Prop::Vanilla;
    const BEAR: &str = Prop::GreenCreature;
    const WOLF: &str = Prop::GreenWhiteCreature;
    const WALKER: &str = Prop::Planeswalker;

    const fn attacks(attacker: Player, defender: Seat) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player { player: defender },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Creatures attacking your opponents and their planeswalkers get the bonus")
            .seats(3)
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[ROAR, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[ELK, BEAR, WOLF])
            .battlefield(P2, &[WALKER, ELK])
            .actions(&[
                THEM.attacks_with(ELK),
                attacks(THEM, P0),
                THEM.attacks_with(BEAR),
                attacks(THEM, P2),
                THEM.attacks_with(WOLF),
                THEM.chooses(DecisionKind::AttackTarget, WALKER),
                Resolve,
                ME.yes(),
                THEM.pt(ELK, 2, 1),
                THEM.pt(BEAR, 4, 2),
                THEM.pt(WOLF, 5, 3),
                Player(P2).answers(DecisionKind::Blocker, Pick::Done),
            ]),
        Scenario::new("A creature attacking your planeswalker gets no bonus")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[ROAR, MOUNTAIN, MOUNTAIN, WALKER])
            .battlefield(P1, &[BEAR])
            .actions(&[
                THEM.attacks_with(BEAR),
                THEM.chooses(DecisionKind::AttackTarget, WALKER),
                Resolve,
                ME.yes(),
                THEM.pt(BEAR, 2, 2),
            ]),
        Scenario::new("An unpaid trigger gives no bonus")
            .battlefield(P0, &[ROAR, MOUNTAIN, MOUNTAIN, BEAR, BEAR])
            .at(1, P0, TurnStep::BeginningOfCombat)
            .actions(&[
                ME.attacks_with(BEAR),
                ME.done_attacking(),
                Resolve,
                ME.no(),
                ME.pt(BEAR, 2, 2),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
