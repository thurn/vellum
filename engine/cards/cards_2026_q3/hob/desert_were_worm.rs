// Generated from the card store by `just card header`: notes go below the end marker.
//! Desert Were-Worm {4}{R}{R}
//! Creature — Dragon Wurm, 0/5
//!
//! This creature gets +2/+0 for each Mountain you control.
//! Whenever you attack with creatures with total power 12 or greater for the first time each turn,
//! untap all attacking creatures. After this phase, there is an additional combat phase.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesertWereWorm
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Mountain),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&const { Trigger::attack(Players::You) })
            .triggers_while(&Condition::AttackedWithTotalPower(Players::You, 12))
            .first_time_each_turn()
            .effect(&sequence(&[
                Effect::Untap(permanents(Filter::All(&[creature(), Filter::Attacking]))),
                Effect::Turn(TurnEffect::AdditionalPhases {
                    after: TurnPhase::Combat,
                    phases: &[TurnPhase::Combat],
                    only: None,
                }),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WORM: &str = Card::DesertWereWorm;
    const MOUNTAIN: &str = Card::Mountain;
    const ASSAULT: &str = Card::RelentlessAssault;
    const SMALL: &str = Prop::GreenCreature;

    /// Goes to the attackers of the next combat of the first turn.
    const COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two attacks with 12 power in one turn trigger only the first time")
            .life(P1, 40)
            .battlefield(
                P0,
                &[
                    WORM, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .actions(&[
                ME.pt(WORM, 12, 5),
                COMBAT,
                ME.passes(),
                ME.attacks_with(WORM),
                stack(1),
                Resolve,
                ME.tapped(WORM, 0),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(28),
                ME.passes(),
                ME.attacks_with(WORM),
                stack(0),
                ME.tapped(WORM, 1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
        Scenario::new("An earlier attack with less power doesn't use up the first time")
            .interaction(&[ASSAULT])
            .hand(P0, &[ASSAULT])
            .battlefield(
                P0,
                &[
                    WORM, SMALL, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .actions(&[
                COMBAT,
                ME.passes(),
                ME.attacks_with(SMALL),
                ME.done_attacking(),
                stack(0),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                ME.casts(ASSAULT),
                Resolve,
                COMBAT,
                ME.passes(),
                ME.attacks_with(WORM),
                ME.done_attacking(),
                stack(1),
                Resolve,
                ME.tapped(WORM, 0),
            ]),
    ];
}
