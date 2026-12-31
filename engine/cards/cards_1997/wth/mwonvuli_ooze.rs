// Generated from the card store by `just card header`: notes go below the end marker.
//! Mwonvuli Ooze {G}
//! Creature — Ooze, 1+*/1+*
//!
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay {2} for each age counter on it.)
//! Mwonvuli Ooze's power and toughness are each equal to 1 plus twice the number of age counters on
//! it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AGE: Amount = Amount::Sum(
    &Amount::Fixed(1),
    &Amount::Times(2, &Amount::Counters(Objects::This, CounterKind::Age)),
);

pub static CARD: CardDef = Printed::MwonvuliOoze
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&AGE, &AGE)],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
