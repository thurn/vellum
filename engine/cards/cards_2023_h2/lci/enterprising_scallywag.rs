// Generated from the card store by `just card header`: notes go below the end marker.
//! Enterprising Scallywag {1}{R}
//! Creature — Goblin Pirate, 2/2
//!
//! At the beginning of your end step, if you descended this turn, create a Treasure token. (You
//! descended if a permanent card was put into your graveyard from anywhere.)
// End of the generated card header.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::EnterprisingScallywag
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::End, you()))
        .effect(&create_tokens(you(), &TREASURE, 1))
        .only_if(&you_descended())])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::TREASURE_TOKEN;

    const SCALLYWAG: &str = Card::EnterprisingScallywag;

    /// The ability triggers only at its controller's own end step, each of them: descending
    /// on the opponent's turn makes nothing at that turn's end step, and descending on the
    /// controller's next turn makes a Treasure at its end step.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only your own end step makes a Treasure, each turn you descended")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SCALLYWAG, Card::Swamp, Card::Island, Card::Island])
            .hand(P0, &[Prop::FlashCreature, Prop::FlashCreature])
            .battlefield(P1, &[Card::Island; 4])
            .hand(P1, &[Prop::Instant, Prop::Instant])
            .actions(&[
                ME.casts(Prop::FlashCreature),
                THEM.casts(Prop::Instant),
                Resolve,
                ME.has(Zone::Graveyard, Prop::FlashCreature, 1),
                advance_to(2, TurnStep::End),
                stack(0),
                ME.controls(TREASURE_TOKEN, 0),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(Prop::FlashCreature),
                THEM.casts(Prop::Instant),
                ME.has(Zone::Graveyard, Prop::FlashCreature, 2),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(TREASURE_TOKEN, 1),
            ]),
        Scenario::new("A Treasure's one mana does not pay for a two-mana spell")
            .battlefield(P0, &[SCALLYWAG])
            .permanents(P0, &[Permanent::token(TREASURE_TOKEN)])
            .hand(P0, &[Prop::GreenCreature, Card::Forest])
            .actions(&[ME.can_activate(Prop::GreenCreature, false)]),
    ];
}
