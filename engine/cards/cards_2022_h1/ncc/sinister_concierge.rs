// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinister Concierge {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! When this creature dies, you may exile it and put three time counters on it. If you do, exile up
//! to one target creature and put three time counters on it. Each card exiled this way that doesn't
//! have suspend gains suspend. (For each card with suspend, its owner removes a time counter from
//! it at the beginning of their upkeep. When the last is removed, they may cast it without paying
//! its mana cost. Those creature spells have haste.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinisterConcierge
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
        .effect(&sequence(&[
            may(
                you(),
                &sequence(&[
                    exile(Objects::TriggeredOnIn(Zone::Graveyard)),
                    add_counters(those(), CounterKind::Time, 3),
                ]),
            ),
            if_then(
                if_you_do(),
                &sequence(&[
                    exile(target()),
                    add_counters(those(), CounterKind::Time, 3),
                    Effect::Keyword(&KeywordEffect::GainSuspend(Objects::ExiledThisWay)),
                ]),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONCIERGE: &str = Card::SinisterConcierge;

    /// The Concierge blocks a creature of the opponent's on turn 2 and dies.
    const fn dies(title: &'static str) -> Scenario {
        Scenario::new(title)
            .battlefield(P0, &[CONCIERGE])
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .library(P0, &[Card::Island; 9])
            .library(P1, &[Card::Island; 9])
            .at(2, P1, TurnStep::PrecombatMain)
    }

    pub const SCENARIOS: &[Scenario] = &[
        dies("Sinister Concierge suspends itself and a creature").actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(Prop::GreenWhiteCreature),
            ME.chooses(DecisionKind::Blocker, CONCIERGE),
            ME.target_count(1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Exile, CONCIERGE, 1),
            THEM.has(Zone::Exile, Prop::GreenWhiteCreature, 1),
            // The owner of each removes the counters at the beginning of their own upkeep and may
            // then cast it.
            advance_to(7, TurnStep::Upkeep),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, CONCIERGE),
            Resolve,
            ME.controls(CONCIERGE, 1),
            advance_to(7, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(8, TurnStep::Upkeep),
            Resolve,
            Resolve,
            THEM.chooses(DecisionKind::CastOffer, Prop::GreenWhiteCreature),
            Resolve,
            THEM.controls(Prop::GreenWhiteCreature, 1),
        ]),
        // The rest happens only if the Concierge was exiled.
        dies("Sinister Concierge left in the graveyard exiles nothing").actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(Prop::GreenWhiteCreature),
            ME.chooses(DecisionKind::Blocker, CONCIERGE),
            ME.target_count(1),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, CONCIERGE, 1),
            THEM.controls(Prop::GreenWhiteCreature, 1),
        ]),
    ];
}
