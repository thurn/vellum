// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Imp {2}{U}
//! Creature — Imp, 1/1
//!
//! Flying
//! Phasing (This phases in or out before you untap during each of your untap steps. While it's
//! phased out, it's treated as though it doesn't exist.)
//! Whenever this creature phases out, discard a card.
//! Whenever this creature phases in, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisImp
    .keywords(Keywords::FLYING.union(Keywords::PHASING))
    .abilities(&[
        Ability::triggered(&Trigger::PHASES_OUT).effect(&discard(you(), 1)),
        Ability::triggered(&Trigger::PHASES_IN).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const IMP: &str = Card::TeferisImp;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it discards a card as it phases out and draws one as it phases in")
                .at(2, P1, TurnStep::PostcombatMain)
                .battlefield(P0, &[IMP])
                .hand(P0, &[ISLAND])
                .library(P0, &[ISLAND; 6])
                .actions(&[
                    advance_to(3, TurnStep::Upkeep),
                    ME.controls(IMP, 0),
                    stack(1),
                    Resolve,
                    ME.has_cards(Zone::Hand, 0),
                    advance_to(5, TurnStep::Upkeep),
                    ME.controls(IMP, 1),
                    stack(1),
                    Resolve,
                    // The card drawn in its controller's last draw step, and this one.
                    ME.has_cards(Zone::Hand, 2),
                ]),
        ];
}
