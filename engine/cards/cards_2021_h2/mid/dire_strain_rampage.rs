// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire-Strain Rampage {1}{R}{G}
//! Sorcery
//!
//! Destroy target artifact, enchantment, or land. If a land was destroyed this way, its controller
//! may search their library for up to two basic land cards, put them onto the battlefield tapped,
//! then shuffle. Otherwise, its controller may search their library for a basic land card, put it
//! onto the battlefield tapped, then shuffle.
//! Flashback {3}{R}{G}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::DireStrainRampage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::ARTIFACT.union(Types::ENCHANTMENT).union(Types::LAND),
        )))
        .effect(&sequence(&[
            destroy(target()),
            if_else(
                Condition::Is(Objects::DestroyedBySpell, land()),
                &may(
                    its_controller(),
                    &Effect::Search {
                        player: its_controller(),
                        filter: BASIC_LAND,
                        count: Amount::Fixed(2),
                        found: Found::OntoBattlefieldTapped,
                    },
                ),
                &may(
                    its_controller(),
                    &search(its_controller(), BASIC_LAND, Found::OntoBattlefieldTapped),
                ),
            ),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{R}{G}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
