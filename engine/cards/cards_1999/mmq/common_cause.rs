// Generated from the card store by `just card header`: notes go below the end marker.
//! Common Cause {2}{W}
//! Enchantment
//!
//! Nonartifact creatures get +2/+2 as long as they all share a color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// That there is no such permanent.
const fn none_but(others: &'static Objects) -> Condition {
    Condition::Compare(Amount::Count(others), Comparison::Equal, Amount::Fixed(0))
}

pub static CARD: CardDef = Printed::CommonCause
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
        ])),
        // They all share a color when there is a color that none of them lacks.
        condition: Some(Condition::Any(&[
            none_but(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
                Filter::Not(&Filter::colors_unprinted(Colors::WHITE)),
            ]))),
            none_but(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
                Filter::Not(&Filter::colors_unprinted(Colors::BLUE)),
            ]))),
            none_but(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
                Filter::Not(&Filter::colors_unprinted(Colors::BLACK)),
            ]))),
            none_but(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
                Filter::Not(&Filter::colors_unprinted(Colors::RED)),
            ]))),
            none_but(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
                Filter::Not(&Filter::colors_unprinted(Colors::GREEN)),
            ]))),
        ])),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Creatures that all share a color get +2/+2, an artifact one aside")
            .battlefield(P0, &[Card::CommonCause, Card::SavannahLions, Card::Plains])
            .battlefield(P1, &[Card::SavannahLions, Card::Ornithopter])
            .actions(&[
                ME.pt(Card::SavannahLions, 4, 3),
                THEM.pt(Card::SavannahLions, 4, 3),
                THEM.pt(Card::Ornithopter, 0, 2),
            ]),
        Scenario::new("One creature of another color takes the bonus from every creature")
            .battlefield(P0, &[Card::CommonCause, Card::SavannahLions])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.pt(Card::SavannahLions, 2, 1),
                ME.creature(Card::SavannahLions, true),
            ]),
    ];
}
