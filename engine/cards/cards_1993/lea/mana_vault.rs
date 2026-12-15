// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Vault {1}
//! Artifact
//!
//! This artifact doesn't untap during your untap step.
//! At the beginning of your upkeep, you may pay {4}. If you do, untap this artifact.
//! At the beginning of your draw step, if this artifact is tapped, it deals 1 damage to you.
//! {T}: Add {C}{C}{C}.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaVault
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{4}")),
            if_then(if_you_do(), &Effect::Untap(this())),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Draw, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .effect(&deal_damage_to(you(), 1)),
        Ability::mana(Cost::TAP, ManaSet::of(ManaColor::Colorless, 3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VAULT: &str = Card::ManaVault;

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        setup("Tapped Mana Vault stays tapped during untap, pays {4} at upkeep to untap, and deals no draw-step damage")
            .permanents(P0, &[Permanent::new(VAULT).tapped()])
            .battlefield(P0, &[Card::Island; 4])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                ME.tapped(VAULT, 1),
                stack(1),
                Resolve,
                ME.yes(),
                ME.tapped(VAULT, 0),
                advance_to(3, TurnStep::Draw),
                stack(0),
                ME.life(20),
            ]),
        setup("Tapped Mana Vault with three lands is not asked at upkeep and deals 1 damage in draw step")
            .permanents(P0, &[Permanent::new(VAULT).tapped()])
            .battlefield(P0, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.tapped(VAULT, 1),
                advance_to(3, TurnStep::Draw),
                stack(1),
                Resolve,
                ME.life(19),
            ]),
        setup("Mana Vault adds {C}{C}{C} and cannot pay {4} with its own mana while tapped")
            .battlefield(P0, &[VAULT, Card::Plains, Card::Plains])
            .hand(P0, &[Prop::Flier])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                advance_to(3, TurnStep::Draw),
                ME.life(20),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Prop::Flier),
                ME.tapped(VAULT, 1),
                advance_to(5, TurnStep::Upkeep),
                Resolve,
                ME.tapped(VAULT, 1),
                advance_to(5, TurnStep::Draw),
                Resolve,
                ME.life(19),
            ]),
        setup("Untapped Mana Vault in upkeep does not trigger in draw step")
            .battlefield(P0, &[VAULT, Card::Island, Card::Island, Card::Island, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                advance_to(3, TurnStep::Draw),
                stack(0),
                ME.life(20),
            ]),
    ];
}
