// Generated from the card store by `just card header`: notes go below the end marker.
//! Craig Boone, Novac Guard {1}{R}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Reach, lifelink
//! One for My Baby — Whenever you attack with two or more creatures, put two quest counters on
//! Craig Boone. When you do, Craig Boone deals damage equal to the number of quest counters on it
//! to up to one target creature unless that creature's controller has Craig Boone deal that much
//! damage to them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const QUESTS: Amount = Amount::Counters(Objects::This, CounterKind::Quest);

pub static CARD: CardDef = Printed::CraigBooneNovacGuard
    .keywords(Keywords::LIFELINK.union(Keywords::REACH))
    .abilities(&[
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::at_least(2),
        ))
        // The reflexive ability triggers once for every two counters put this way, so twice
        // if a replacement effect doubles them.
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Quest, 2),
            do_times(
                &Amount::DividedBy {
                    of: &Amount::ThatMany,
                    by: 2,
                },
                &reflexive_always(1),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&first_willing(
                controller_of(target()),
                &Effect::DealDamage {
                    to: Recipients::Players(Players::ThatPlayer),
                    amount: QUESTS,
                },
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: QUESTS,
                },
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "One for My Baby")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CRAIG: &str = Card::CraigBooneNovacGuard;
    const BEARS: &str = Card::GrizzlyBears;
    const HILL: &str = Card::HillGiant;
    const RESONATOR: &str = Card::StrionicResonator;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Craig Boone, Novac Guard's damage is taken by the target's controller")
            .battlefield(P0, &[CRAIG, HILL])
            // Tapped, so no block is asked for.
            .permanents(P1, &[Permanent::new(BEARS).tapped()])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CRAIG),
                ME.attacks_with(HILL),
                ME.target_count(1),
                ME.targets(BEARS),
                Resolve,
                THEM.yes(),
                advance_to(1, TurnStep::EndOfCombat),
                ME.counters(CRAIG, CounterKind::Quest, 2),
                // 2 from the ability, then 6 in combat.
                THEM.life(12),
                THEM.controls(BEARS, 1),
                ME.life(25),
            ]),
        Scenario::new("Craig Boone, Novac Guard damages the creature when its controller declines")
            .battlefield(P0, &[CRAIG, HILL])
            .battlefield(P1, &[BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CRAIG),
                ME.attacks_with(HILL),
                ME.target_count(1),
                ME.targets(BEARS),
                Resolve,
                THEM.no(),
                // Only the attackers' combat damage, and lifelink for both of Craig's.
                THEM.life(14),
                THEM.controls(BEARS, 0),
                ME.life(25),
            ]),
        // The copy and the original each offer the choice to the target's controller.
        Scenario::new("Craig Boone, Novac Guard's copied reflexive trigger asks twice")
            .interaction(&[RESONATOR])
            .battlefield(P0, &[CRAIG, HILL, RESONATOR, Card::Plains, Card::Plains])
            .battlefield(P1, &[BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(CRAIG),
                ME.attacks_with(HILL),
                Resolve,
                ME.target_count(1),
                ME.targets(BEARS),
                ME.activates(RESONATOR, 0),
                Resolve,
                // The copy keeps its target.
                ME.targets(BEARS),
                stack(2),
                Resolve,
                THEM.yes(),
                Resolve,
                THEM.no(),
                // 2 taken from the copy, then 6 in combat.
                THEM.life(12),
                THEM.controls(BEARS, 0),
            ]),
    ];
}
