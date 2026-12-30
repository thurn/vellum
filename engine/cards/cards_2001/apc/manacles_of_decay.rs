// Generated from the card store by `just card header`: notes go below the end marker.
//! Manacles of Decay {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack.
//! {B}: Enchanted creature gets -1/-1 until end of turn.
//! {R}: Enchanted creature can't block this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaclesOfDecay
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{R}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::Block(Objects::AttachedTo),
                when: When::Never,
            },
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // See CR 611.2c: the creature is found once, as the ability resolves.
        Scenario::new("The enchanted creature still can't block once the Aura has left")
            .hand(P0, &[Card::ManaclesOfDecay])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Prop::GreenWhiteCreature,
                ],
            )
            .hand(P1, &[Prop::Removal])
            .battlefield(
                P1,
                &[
                    Prop::GreenCreature,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(Card::ManaclesOfDecay),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.activates(Card::ManaclesOfDecay, 3),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(Card::ManaclesOfDecay),
                ME.has(Zone::Hand, Card::ManaclesOfDecay, 1),
                ME.attacks_with(Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
    ];
}
