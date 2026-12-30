// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Cutter {3}{G}
//! Creature — Beast, 2/2
//!
//! If you control a Forest, rather than pay this spell's mana cost, you may have each other player
//! gain 5 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudCutter
    .casting(&[CastingOption::alternative_if(
        &exists(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Forest),
        ]))),
        ManaCost::NONE,
        &[CostPart::EachOtherPlayerGainsLife(5)],
    )])
    .card();
