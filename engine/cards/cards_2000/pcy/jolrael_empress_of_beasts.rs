// Generated from the card store by `just card header`: notes go below the end marker.
//! Jolrael, Empress of Beasts {3}{G}{G}
//! Legendary Creature — Human Spellshaper, 3/3
//!
//! {2}{G}, {T}, Discard two cards: All lands target player controls become 3/3 creatures until end
//! of turn. They're still lands.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JolraelEmpressOfBeasts
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{G}"),
        &[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Discard,
                Chosen {
                    zone: Zone::Hand,
                    filter: Filter::Any,
                    other: false,
                    measure: Measure::Count(2),
                },
            ),
        ],
    ))
    .target(&TargetSpec::player())
    .effect(&modify(
        permanents_controlled_by(&target_player(), Filter::Types(Types::LAND)),
        &[
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            Modification::AddTypes(Types::CREATURE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
