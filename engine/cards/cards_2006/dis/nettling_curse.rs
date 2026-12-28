// Generated from the card store by `just card header`: notes go below the end marker.
//! Nettling Curse {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature attacks or blocks, its controller loses 3 life.
//! {1}{R}: Enchanted creature attacks this turn if able.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NettlingCurse
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &Trigger::of(TriggerEvent::Attacks, vellum_card::Subject::AttachedTo).also(
                &Trigger::of(
                    TriggerEvent::Blocks { what: None },
                    vellum_card::Subject::AttachedTo,
                ),
            ),
        )
        .effect(&lose_life(controller_of(Objects::AttachedTo), 3)),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::MustAttack(Objects::AttachedTo),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::NettlingCurse;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Nettling Curse's creature must still attack after the Aura is destroyed",
            )
            .interaction(&[Card::Disenchant])
            .hand(P0, &[CURSE, Card::Disenchant])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature, Prop::Flier])
            .actions(&[
                ME.casts(CURSE),
                ME.targets(Prop::GreenCreature),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.activates(CURSE, 2),
                Resolve,
                THEM.passes(),
                ME.casts(Card::Disenchant),
                Resolve,
                THEM.passes(),
                // The flier or the green creature, with no way to declare no attackers.
                THEM.deciding(DecisionKind::Attacker, 2),
                THEM.attacks_with(Prop::GreenCreature),
            ]),
        ];
}
