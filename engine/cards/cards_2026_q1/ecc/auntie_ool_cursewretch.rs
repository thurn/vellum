// Generated from the card store by `just card header`: notes go below the end marker.
//! Auntie Ool, Cursewretch {1}{B}{R}{G}
//! Legendary Creature — Goblin Warlock, 4/4
//!
//! Ward—Blight 2. (To blight 2, a player puts two -1/-1 counters on a creature they control.)
//! Whenever one or more -1/-1 counters are put on a creature, draw a card if you control that
//! creature. If you don't control it, its controller loses 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuntieOolCursewretch
    .abilities(&[
        Ability::ward(Cost::blight(2)),
        Ability::triggered(
            &Trigger::counters_put(
                Some(CounterKind::MinusOne),
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
            .batched(),
        )
        .effect(&if_else(
            Condition::Is(Objects::TriggeredOn, Filter::Whose(&Players::You)),
            &draw(you(), 1),
            &lose_life(Players::ControllerOf(Objects::TriggeredOn), 1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AUNTIE: &str = Card::AuntieOolCursewretch;
    const BOLT: &str = Card::LightningBolt;
    const ROT: &str = Card::BlightRot;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Paying Auntie Ool's ward blight lets the spell resolve and makes the opponent lose 1 life",
        )
        .interaction(&[BOLT])
        .battlefield(P0, &[AUNTIE])
        .battlefield(P1, &[Card::Mountain, BEAR])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(AUNTIE),
            THEM.yes(),
            Resolve,
            THEM.life(19),
            THEM.controls(BEAR, 0),
            ME.controls(AUNTIE, 1),
        ]),
        Scenario::new(
            "An opponent with no creatures cannot pay Auntie Ool's ward blight and the spell is countered",
        )
        .interaction(&[BOLT])
        .battlefield(P0, &[AUNTIE])
        .battlefield(P1, &[Card::Mountain])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(AUNTIE),
            ME.controls(AUNTIE, 1),
        ]),
        Scenario::new(
            "Putting -1/-1 counters on a creature you control draws a card with Auntie Ool",
        )
        .interaction(&[ROT])
        .battlefield(P0, &[AUNTIE, Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P0, &[ROT])
        .library(P0, &[Card::Forest, Card::Forest])
        .actions(&[
            ME.casts(ROT),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.life(20),
        ]),
    ];
}
