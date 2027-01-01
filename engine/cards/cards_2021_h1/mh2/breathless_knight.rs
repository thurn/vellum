// Generated from the card store by `just card header`: notes go below the end marker.
//! Breathless Knight {1}{W}{B}
//! Creature — Spirit Knight, 2/2
//!
//! Flying, lifelink
//! Whenever this creature or another creature you control enters, if that creature entered from a
//! graveyard or you cast it from a graveyard, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::BreathlessKnight
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::triggered(
        &Trigger::of(
            TriggerEvent::EntersFromOrCastFrom(Zone::Graveyard),
            Subject::ThisOr(creature_you_control()),
        )
        .whose(you()),
    )
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KNIGHT: &str = Card::BreathlessKnight;
    /// "You may cast this card from your graveyard as long as you control a Zombie."
    const CRAWLER: &str = Card::Gravecrawler;
    const ZOMBIE: &str = Card::WalkingCorpse;

    /// The opponent can cast Gravecrawler from their graveyard, and you have `answer` and its mana.
    const fn theirs(title: &'static str, answer: &'static [&'static str]) -> Scenario {
        Scenario::new(title)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    KNIGHT,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, answer)
            .battlefield(P1, &[ZOMBIE, Card::Swamp])
            .graveyard(P1, &[CRAWLER])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Breathless Knight counts a creature you cast from your graveyard")
            .interaction(&[CRAWLER, ZOMBIE])
            .battlefield(P0, &[KNIGHT, ZOMBIE, Card::Swamp])
            .graveyard(P0, &[CRAWLER])
            .actions(&[
                ME.casts(CRAWLER),
                Resolve,
                Resolve,
                ME.controls(CRAWLER, 1),
                ME.counters(KNIGHT, CounterKind::PlusOne, 1),
            ]),
        // "You" did not cast it: its caster is the player who put it on the stack.
        theirs(
            "Breathless Knight ignores a spell you took from the player who cast it",
            &[Card::Aethersnatch],
        )
        .interaction(&[CRAWLER, ZOMBIE, Card::Aethersnatch])
        .actions(&[
            THEM.casts(CRAWLER),
            ME.casts(Card::Aethersnatch),
            Resolve,
            ME.controls(CRAWLER, 1),
            stack(0),
            ME.counters(KNIGHT, CounterKind::PlusOne, 0),
        ]),
        // The opponent cast it, and only the permanent is yours.
        theirs(
            "Breathless Knight ignores a creature that enters under your control instead",
            &[Card::GatherSpecimens],
        )
        .interaction(&[CRAWLER, ZOMBIE, Card::GatherSpecimens])
        .actions(&[
            THEM.casts(CRAWLER),
            ME.casts(Card::GatherSpecimens),
            Resolve,
            ME.controls(CRAWLER, 1),
            stack(0),
            ME.counters(KNIGHT, CounterKind::PlusOne, 0),
        ]),
    ];
}
