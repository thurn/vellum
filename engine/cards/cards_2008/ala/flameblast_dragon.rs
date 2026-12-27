// Generated from the card store by `just card header`: notes go below the end marker.
//! Flameblast Dragon {4}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! Whenever this creature attacks, you may pay {X}{R}. If you do, it deals X damage to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::FlameblastDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            may_pay(you(), mana("{X}{R}")),
            if_then(
                if_you_do(),
                &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::X,
                },
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAGON: &str = Card::FlameblastDragon;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Dragon targets a player before its controller chooses X on resolution")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(
                P0,
                &[DRAGON, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .actions(&[
                ME.attacks_with(DRAGON),
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                ME.x(2),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(13),
            ]),
        Scenario::new("Paying for two damage kills the targeted creature before blockers")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(
                P0,
                &[DRAGON, Card::Mountain, Card::Mountain, Card::Mountain],
            )
            .battlefield(P1, &[Card::GrizzlyBears])
            .actions(&[
                ME.attacks_with(DRAGON),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                ME.yes(),
                ME.x(2),
                THEM.has(Zone::Graveyard, Card::GrizzlyBears, 1),
            ]),
        Scenario::new("Declining the payment deals only combat damage")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[DRAGON, Card::Mountain])
            .actions(&[
                ME.attacks_with(DRAGON),
                ME.targets_player(THEM),
                Resolve,
                ME.no(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
            ]),
    ];
}
