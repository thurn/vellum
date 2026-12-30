// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellweaver Duo {6}{U}
//! Creature — Human Wizard, 4/4
//!
//! Assist (Another player can pay up to {6} of this spell's cost.)
//! When this creature enters, you may return target tapped creature to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellweaverDuo
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Assist])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
