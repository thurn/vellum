// Generated from the card store by `just card header`: notes go below the end marker.
//! Misfortune's Gain {3}{W}
//! Sorcery
//!
//! Destroy target creature. Its owner gains 4 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MisfortunesGain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            gain_life(owner_of(target()), 4),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
