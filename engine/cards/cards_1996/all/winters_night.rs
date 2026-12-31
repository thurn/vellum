// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter's Night {R}{G}{W}
//! World Enchantment
//!
//! Whenever a player taps a snow land for mana, that player adds one mana of any type that land
//! produced. That land doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WintersNight
    .abilities(&[Ability::mana_change(&ManaChange::adds(
        Tapped::A(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::SNOW),
        ])),
        Added::TypeProduced,
    ))
    .effect(&skip_next_untap(Objects::TriggeredOn))])
    .card();
