// Generated from the card store by `just card header`: notes go below the end marker.
//! Thallid Omnivore {3}{B}
//! Creature — Fungus, 3/3
//!
//! {1}, Sacrifice another creature: This creature gets +2/+2 until end of turn. If a Saproling was
//! sacrificed this way, you gain 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThallidOmnivore
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
    ))
    .effect(&sequence(&[
        modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        if_then(
            Condition::Is(
                Objects::Paid(CostAction::Sacrifice),
                Filter::Subtype(Subtype::Saproling),
            ),
            &gain_life(you(), 2),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
