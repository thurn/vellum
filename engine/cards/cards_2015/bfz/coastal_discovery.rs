// Generated from the card store by `just card header`: notes go below the end marker.
//! Coastal Discovery {3}{U}
//! Sorcery
//!
//! Draw two cards.
//! Awaken 4—{5}{U} (If you cast this spell for {5}{U}, also put four +1/+1 counters on target land
//! you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoastalDiscovery
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        )
        .effect(&sequence(&[
            draw(you(), 2),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(target(), 4),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{5}{U}"),
        counters: 4,
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
