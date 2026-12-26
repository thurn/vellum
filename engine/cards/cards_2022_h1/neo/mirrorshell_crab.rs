// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrorshell Crab {5}{U}{U}
//! Artifact Creature — Crab, 5/7
//!
//! Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {3}.)
//! Channel — {2}{U}, Discard this card: Counter target spell or ability unless its controller pays
//! {3}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorshellCrab
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::channel(mana("{2}{U}"))
            .target(&TargetSpec::spell_or_ability())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{3}"))),
    ])
    .card();
