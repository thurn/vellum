// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter, Cursed Rider {U}{B}
//! Legendary Creature — Human Warlock, 3/2
//!
//! Ward—Pay 2 life.
//! Artifacts you control have "Ward—Pay 2 life."
//! Exhaust — {2}{U}{B}, {T}, Exile X artifact cards from your graveyard: Each other nonartifact
//! creature gets -X/-X until end of turn. (Activate each exhaust ability only once.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Ward—Pay 2 life."
const fn ward_pay_2_life() -> Ability {
    Ability::ward(Cost::part(&CostPart::Life(2)))
}

pub static CARD: CardDef = Printed::WinterCursedRider
    .abilities(&[
        ward_pay_2_life(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::of(
            mana("{2}{U}{B}"),
            &[
                CostPart::TAP,
                CostPart::exile_x_from_graveyard(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            ]))),
            &[Modification::minus_pt_by(&Amount::X, &Amount::X)],
            Duration::EndOfTurn,
        ))
        .exhaust(),
    ])
    .grants(&[ward_pay_2_life()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
