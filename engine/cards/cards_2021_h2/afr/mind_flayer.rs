// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Flayer {3}{U}{U}
//! Creature — Horror, 3/3
//!
//! Dominate Monster — When this creature enters, gain control of target creature for as long as you
//! control this creature.
// End of the generated card header.
// Provisional (unread b180466a2270, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindFlayer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::WhileSource(SourceBound::YOU_CONTROL),
        ))])
    .flavor_words(&[FlavorWord::new(0, "Dominate Monster")])
    .card();
