// Generated from the card store by `just card header`: notes go below the end marker.
//! Witherbloom Apprentice {B}{G}
//! Creature — Human Druid, 2/2
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, each opponent loses 1 life
//! and you gain 1 life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitherbloomApprentice
    .abilities(&[Ability::triggered(&Trigger::casts_or_copies(
        Players::You,
        instant_or_sorcery(),
    ))
    .effect(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))
    .magecraft()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOLT: &str = Card::LightningBolt;
    const FORK: &str = Card::Fork;

    /// The trigger fires on Lightning Bolt cast, on Fork cast and on the copy Fork puts on the
    /// stack, which is not cast (CR 707.10) but is copied.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Witherbloom Apprentice drains for a spell that copies another and for the copy",
    )
    .interaction(&[BOLT, FORK])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[Card::WitherbloomApprentice, Card::Mountain, Card::Mountain],
    )
    .battlefield(P1, &[Card::Mountain])
    .hand(P0, &[FORK])
    .hand(P1, &[BOLT])
    .actions(&[
        THEM.casts(BOLT),
        THEM.targets_player(ME),
        ME.casts(FORK),
        Resolve,
        Resolve,
        // Fork resolves, and its controller keeps the copy's target.
        ME.targets_player(THEM),
        Resolve,
        Resolve,
        Resolve,
        THEM.life(15),
        ME.life(19),
    ])];
}
