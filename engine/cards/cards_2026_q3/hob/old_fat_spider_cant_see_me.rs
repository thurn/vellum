// Generated from the card store by `just card header`: notes go below the end marker.
//! Old Fat Spider Can't See Me {2}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Target creature you control gains hexproof for as long as this Saga remains on the
//! battlefield.
//! II — Prevent all damage that would be dealt by up to one target creature for as long as this
//! Saga remains on the battlefield.
//! III, IV — Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OldFatSpiderCantSeeMe
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::WhileSource(SourceBound::REMAINS),
            )),
        Ability::chapter(2)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&prevent_all_damage_while_source_remains(
                Recipients::Permanents(target()),
                PreventSide::By,
            )),
        Ability::chapters::<3, 4>().effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
