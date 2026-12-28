// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthen Goo {2}{R}
//! Creature — Ooze, 2/2
//!
//! Trample
//! Cumulative upkeep {R} or {G} (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! This creature gets +1/+1 for each age counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthenGoo
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{R/G}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Age),
                &Amount::Counters(Objects::This, CounterKind::Age),
                PtSigns::Plus,
            )],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
