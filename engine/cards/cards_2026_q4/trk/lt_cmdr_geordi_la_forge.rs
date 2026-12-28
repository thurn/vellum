// Generated from the card store by `just card header`: notes go below the end marker.
//! Lt. Cmdr. Geordi La Forge {2}{U}
//! Legendary Creature — Human Artificer, 3/2
//!
//! If you would put one or more charge counters on an artifact you control, put twice that many
//! charge counters on that artifact instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

const DOUBLED: Replacement = Replacement {
    replaces: Replaced::Counters {
        objects: &Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        kind: Some(CounterKind::Charge),
        only_effects: false,
        by: Some(Players::You),
        players: None,
    },
    rewrite: Rewrite::Multiply(2),
};

pub static CARD: CardDef = Printed::LtCmdrGeordiLaForge
    .abilities(&[Ability::replacing(&DOUBLED)])
    .card();
