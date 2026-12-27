// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunting Wilds {3}{G}
//! Sorcery
//!
//! Kicker {3}{G} (You may pay an additional {3}{G} as you cast this spell.)
//! Search your library for up to two Forest cards, put them onto the battlefield tapped, then
//! shuffle.
//! If this spell was kicked, untap all Forests put onto the battlefield this way. They become 3/3
//! green creatures with haste that are still lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HuntingWilds
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Search {
            player: you(),
            filter: Filter::Subtype(Subtype::Forest),
            count: Amount::Fixed(2),
            found: Found::OntoBattlefieldTapped,
        },
        if_then(
            Condition::Paid(CastingKind::Kicker),
            &sequence(&[
                Effect::Untap(those()),
                modify(
                    those(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::SetColors(Colors::GREEN),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::Indefinite,
                ),
            ]),
        ),
    ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
