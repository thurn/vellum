// Generated from the card store by `just card header`: notes go below the end marker.
//! Dúnedain Rangers {3}{G}
//! Creature — Human Ranger, 4/4
//!
//! Landfall — Whenever a land you control enters, if you don't control a Ring-bearer, the Ring
//! tempts you.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DunedainRangers
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .landfall()
    .only_if(&Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::RingBearer(&Players::You),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )))
    .effect(&ring_tempts(you()))])
    .card()
    .creating(&crate::designations::RING_LEVELS);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RANGERS: &str = Card::DunedainRangers;
    const BOROMIR: &str = Card::BoromirWardenOfTheTower;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A land entering with no Ring-bearer tempts")
            .battlefield(P0, &[RANGERS])
            .hand(P0, &[Card::Forest])
            .actions(&[
                ME.plays(Card::Forest),
                Resolve,
                ME.ring_level(1),
                ME.ring_bearer(Some(RANGERS)),
            ]),
        Scenario::new("A land entering with a Ring-bearer does nothing")
            .battlefield(P0, &[RANGERS])
            .ring_level(P0, 1)
            .ring_bearer(P0, RANGERS)
            .hand(P0, &[Card::Forest])
            .actions(&[ME.plays(Card::Forest), stack(0), ME.ring_level(1)]),
        // CR 603.4: the trigger checks its condition again as it resolves. Boromir's sacrifice
        // in response makes Rangers the Ring-bearer, so the trigger does nothing.
        Scenario::new("The trigger checks for a Ring-bearer again as it resolves")
            .interaction(&[BOROMIR])
            .battlefield(P0, &[RANGERS, BOROMIR])
            .hand(P0, &[Card::Forest])
            .actions(&[
                ME.plays(Card::Forest),
                ME.activates(BOROMIR, 1),
                Resolve,
                ME.ring_level(1),
                Resolve,
                ME.ring_level(1),
                ME.ring_bearer(Some(RANGERS)),
            ]),
    ];
}
