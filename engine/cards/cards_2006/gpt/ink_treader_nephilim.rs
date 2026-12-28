// Generated from the card store by `just card header`: notes go below the end marker.
//! Ink-Treader Nephilim {R}{G}{W}{U}
//! Creature — Nephilim, 3/3
//!
//! Whenever a player casts an instant or sorcery spell, if that spell targets only this creature,
//! copy the spell for each other creature that spell could target. Each copy targets a different
//! one of those creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A player casts an instant or sorcery spell".
const CAST: Trigger = Trigger::casts(Players::EachPlayer, instant_or_sorcery());

/// "That spell targets only this creature", asked as it is cast and again as the ability resolves.
const TARGETS_ONLY_THIS: Condition = Condition::Is(
    Objects::TriggeredOn,
    Filter::Targets {
        what: &Recipients::Permanents(Objects::This),
        only: true,
    },
);

/// "Each other creature that spell could target".
static COPY: Effect = Effect::OnStack(StackEffect::CopyTargeting {
    of: Objects::TriggeredOn,
    to: Objects::Other(&permanents(Filter::All(&[
        creature(),
        Filter::CouldBeTargetedBy(&Objects::TriggeredOn),
    ]))),
});

pub static CARD: CardDef = Printed::InkTreaderNephilim
    .abilities(&[Ability::triggered(&CAST)
        .only_if(&TARGETS_ONLY_THIS)
        .effect(&COPY)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TREADER: &str = Card::InkTreaderNephilim;
    const SWARM: &str = Card::FeedTheSwarm;

    // The copy is its controller's, who is no opponent of themselves, so it won't resolve.
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an opponent's spell copies to the creatures that it could target")
                .interaction(&[SWARM, Card::Shock])
                .at(2, P1, TurnStep::PrecombatMain)
                // The instant in hand keeps P0's priority open.
                .battlefield(P0, &[TREADER, Card::GrizzlyBears, Card::Mountain])
                .hand(P0, &[Card::Shock])
                .hand(P1, &[SWARM])
                .battlefield(P1, &[Card::Swamp, Card::Swamp])
                .actions(&[
                    THEM.casts(SWARM),
                    THEM.targets(TREADER),
                    // The spell and the trigger, then the spell and its copy.
                    stack(2),
                    ME.passes(),
                    stack(2),
                ]),
        ];
}
