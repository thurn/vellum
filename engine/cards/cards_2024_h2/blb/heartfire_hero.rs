// Generated from the card store by `just card header`: notes go below the end marker.
//! Heartfire Hero {R}
//! Creature — Mouse Soldier, 1/1
//!
//! Valiant — Whenever this creature becomes the target of a spell or ability you control for the
//! first time each turn, put a +1/+1 counter on it.
//! When this creature dies, it deals damage equal to its power to each opponent.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartfireHero
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::You))
            .first_time_each_turn()
            .valiant()
            .effect(&add_counters(Objects::This, CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES).effect(&Effect::DealDamage {
            to: Recipients::Players(Players::EachOpponent),
            amount: Amount::Power(Objects::This),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HERO: &str = Card::HeartfireHero;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("valiant resolves before the spell and only triggers once per turn")
            .interaction(&[Card::GiantGrowth])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[HERO, Card::Forest, Card::Forest])
            .hand(P0, &[Card::GiantGrowth, Card::GiantGrowth])
            .actions(&[
                ME.casts(Card::GiantGrowth),
                Resolve, // Valiant trigger resolves before Giant Growth.
                ME.pt(HERO, 2, 2),
                Resolve, // First Giant Growth resolves.
                ME.pt(HERO, 5, 5),
                ME.casts(Card::GiantGrowth),
                Resolve, // Second Giant Growth resolves with no second valiant trigger.
                ME.pt(HERO, 8, 8),
            ]),
        Scenario::new("dies with two counters and deals 3 damage to opponent")
            .interaction(&[Card::LightningBolt])
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[Permanent::new(HERO).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets(HERO),
                Resolve, // Lightning Bolt resolves, killing Heartfire Hero.
                Resolve, // Heartfire Hero's dies trigger resolves.
                THEM.life(17),
            ]),
        Scenario::new("redirecting your own spell onto Heartfire Hero triggers valiant")
            .interaction(&[Card::GiantGrowth, Card::Redirect])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    HERO,
                    Prop::Vanilla,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::GiantGrowth, Card::Redirect])
            .actions(&[
                ME.casts(Card::GiantGrowth),
                ME.targets(Prop::Vanilla),
                ME.casts(Card::Redirect),
                Resolve, // Redirect resolves, changing Giant Growth's target to HERO.
                ME.targets(HERO),
                Resolve, // Valiant triggers and resolves.
                ME.pt(HERO, 2, 2),
                Resolve, // Giant Growth resolves on HERO.
                ME.pt(HERO, 5, 5),
            ]),
        Scenario::new("equipping Heartfire Hero triggers valiant from an ability")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[HERO, Prop::Equipment, Card::Mountain])
            .actions(&[
                ME.activates(Prop::Equipment, 1),
                Resolve, // Valiant triggers and resolves before Equip.
                ME.pt(HERO, 2, 2),
                Resolve, // Equip resolves.
                ME.pt(HERO, 3, 3),
            ]),
        Scenario::new("copying a spell on the stack targeting Heartfire Hero triggers valiant")
            .interaction(&[Card::GiantGrowth, Card::Fork])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    HERO,
                    Prop::Vanilla,
                    Card::Forest,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[Card::GiantGrowth, Card::Fork])
            .actions(&[
                ME.casts(Card::GiantGrowth),
                ME.targets(Prop::Vanilla),
                ME.casts(Card::Fork),
                Resolve, // Fork resolves, copying Giant Growth.
                ME.targets(HERO),
                Resolve, // Valiant triggers and resolves.
                ME.pt(HERO, 2, 2),
                Resolve, // Giant Growth copy resolves on HERO.
                ME.pt(HERO, 5, 5),
                Resolve, // Original Giant Growth resolves on Prop::Vanilla.
            ]),
    ];
}
