// Generated from the card store by `just card header`: notes go below the end marker.
//! Glyph of Destruction {R}
//! Instant
//!
//! Target blocking Wall you control gets +10/+0 until end of combat. Prevent all damage that would
//! be dealt to it this turn. Destroy it at the beginning of the next end step.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlyphOfDestruction
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Wall),
                Filter::Blocking,
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(10, 0)],
                    Duration::EndOfCombat,
                ),
                prevent_all_damage(target()),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
