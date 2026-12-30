// Generated from the card store by `just card header`: notes go below the end marker.
//! Cogwork Librarian {4}
//! Artifact Creature — Construct, 3/3
//!
//! Draft this card face up.
//! As you draft a card, you may draft an additional card from that booster pack. If you do, put
//! this card into that booster pack.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Both lines work only during a draft of booster packs, which a game never holds.
pub static CARD: CardDef = Printed::CogworkLibrarian
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::ExtraPick),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LIBRARIAN: &str = Card::CogworkLibrarian;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Cogwork Librarian is cast as a 3/3 with nothing to activate")
            .hand(P0, &[LIBRARIAN])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.casts(LIBRARIAN),
                Resolve,
                ME.controls(LIBRARIAN, 1),
                ME.pt(LIBRARIAN, 3, 3),
                ME.can_activate(LIBRARIAN, false),
            ]),
        Scenario::new("The opponent's Cogwork Librarian is cast the same way")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[LIBRARIAN])
            .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .actions(&[
                THEM.casts(LIBRARIAN),
                Resolve,
                THEM.controls(LIBRARIAN, 1),
                THEM.pt(LIBRARIAN, 3, 3),
                THEM.can_activate(LIBRARIAN, false),
            ]),
        Scenario::new("Cogwork Librarian attacks as any creature does")
            .battlefield(P0, &[LIBRARIAN])
            .actions(&[
                ME.attacks_with(LIBRARIAN),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(17),
            ]),
    ];
}
