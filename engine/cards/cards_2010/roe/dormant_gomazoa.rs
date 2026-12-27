// Generated from the card store by `just card header`: notes go below the end marker.
//! Dormant Gomazoa {1}{U}{U}
//! Creature — Jellyfish, 5/5
//!
//! Flying
//! This creature enters tapped.
//! This creature doesn't untap during your untap step.
//! Whenever you become the target of a spell, you may untap this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DormantGomazoa
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::YOU_BECOME_TARGET_OF_SPELL)
            .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GOMAZOA: &str = Card::DormantGomazoa;
    const BOLT: &str = Card::LightningBolt;
    const TIM: &str = Card::ProdigalSorcerer;

    const BASE: Scenario = Scenario::setup()
        .interaction(&[BOLT])
        .permanents(P0, &[Permanent::new(GOMAZOA).tapped()])
        .battlefield(P0, &[Card::Mountain])
        .hand(P0, &[BOLT]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("your own spell that targets you untaps it before the spell resolves")
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(ME),
                stack(2),
                Resolve,
                ME.yes(),
                ME.tapped(GOMAZOA, 0),
                stack(1),
                ME.life(20),
                Resolve,
                ME.life(17),
            ]),
        BASE.titled("a spell that targets only the creature does nothing")
            .actions(&[ME.casts(BOLT), ME.targets(GOMAZOA), ME.tapped(GOMAZOA, 1)]),
        BASE.titled("an ability that targets you does nothing")
            .interaction(&[TIM])
            .hand(P0, &[])
            .battlefield(P0, &[TIM])
            .actions(&[
                ME.activates(TIM, 0),
                ME.targets_player(ME),
                stack(1),
                Resolve,
                ME.life(19),
                ME.tapped(GOMAZOA, 1),
            ]),
        BASE.titled("a spell whose target is changed to you untaps it")
            .interaction(&[BOLT, Card::Redirect])
            .battlefield(P0, &[Card::Mountain, Card::Island, Card::Island])
            .hand(P0, &[BOLT, Card::Redirect])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.casts(Card::Redirect),
                ME.targets_player(ME),
                stack(2),
                Resolve,
                ME.yes(),
                ME.tapped(GOMAZOA, 0),
            ]),
        BASE.titled("a copy of a spell that targets you untaps it")
            .interaction(&[BOLT, Card::Twincast])
            .battlefield(P0, &[Card::Mountain, Card::Island, Card::Island])
            .hand(P0, &[BOLT, Card::Twincast])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(ME),
                Resolve,
                ME.no(),
                ME.tapped(GOMAZOA, 1),
                ME.casts(Card::Twincast),
                ME.targets_player(ME),
                // The Bolt, its copy and the ability that the copy triggered.
                stack(3),
                Resolve,
                ME.yes(),
                ME.tapped(GOMAZOA, 0),
            ]),
    ];
}
