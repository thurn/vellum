// Generated from the card store by `just card header`: notes go below the end marker.
//! Agent of Acquisitions {2}
//! Artifact Creature — Construct, 2/1
//!
//! Draft this card face up.
//! Instead of drafting a card from a booster pack, you may draft each card in that booster pack,
//! one at a time. If you do, turn this card face down and you can't draft cards for the rest of
//! this draft round. (You may look at booster packs passed to you.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Both lines work only during a draft of booster packs, which a game never holds.
pub static CARD: CardDef = Printed::AgentOfAcquisitions
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::InsteadDraftWholePack),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AGENT: &str = Card::AgentOfAcquisitions;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Agent of Acquisitions is cast as a 2/1 with nothing to activate")
            .hand(P0, &[AGENT])
            .battlefield(P0, &[ISLAND, ISLAND])
            .actions(&[
                ME.casts(AGENT),
                Resolve,
                ME.controls(AGENT, 1),
                ME.pt(AGENT, 2, 1),
                ME.can_activate(AGENT, false),
            ]),
        Scenario::new("The opponent's Agent of Acquisitions is cast the same way")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[AGENT])
            .battlefield(P1, &[ISLAND, ISLAND])
            .actions(&[
                THEM.casts(AGENT),
                Resolve,
                THEM.controls(AGENT, 1),
                THEM.pt(AGENT, 2, 1),
                THEM.can_activate(AGENT, false),
            ]),
        Scenario::new("Agent of Acquisitions attacks as any creature does")
            .battlefield(P0, &[AGENT])
            .actions(&[
                ME.attacks_with(AGENT),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
        // Its draft lines are abilities it has, so Muraganda Petroglyphs passes it by.
        Scenario::new("Agent of Acquisitions is not a creature with no abilities")
            .interaction(&[Card::MuragandaPetroglyphs])
            .battlefield(P0, &[AGENT, Card::GrizzlyBears, Card::MuragandaPetroglyphs])
            .actions(&[ME.pt(AGENT, 2, 1), ME.pt(Card::GrizzlyBears, 4, 4)]),
    ];
}
