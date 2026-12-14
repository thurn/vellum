// Generated from the card store by `just card header`: notes go below the end marker.
//! Glass of the Guildpact {2}
//! Artifact
//!
//! Multicolored creatures you control get +1/+1.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlassOfTheGuildpact
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Multicolored,
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
