// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughtpicker Witch {B}
//! Creature — Human Wizard, 1/1
//!
//! {1}, Sacrifice a creature: Look at the top two cards of target opponent's library, then exile
//! one of them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtpickerWitch
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::sacrifice(creature())]))
            .target(&TargetSpec::opponent())
            .effect(&Effect::Dig {
                player: you(),
                library: Some(&target_player()),
                look: Amount::Fixed(2),
                take: Taken::Choose(&Choose {
                    filter: Filter::Any,
                    count: 1,
                    up_to: false,
                    to: PutTo::Exile,
                    different: None,
                }),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Top,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
