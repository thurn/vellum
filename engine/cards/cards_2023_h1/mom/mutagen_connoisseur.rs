// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutagen Connoisseur {1}{G}{U}
//! Creature — Vedalken Mutant, 0/5
//!
//! Flying, vigilance
//! This creature gets +1/+0 for each transformed permanent you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MutagenConnoisseur
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Transformed,
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MUTANT: &str = Card::MutagenConnoisseur;

    pub const SCENARIOS: &[Scenario] = &[
        // Truga Cliffcharger is transformed. The Siege with its front face up is not, and neither
        // is Soporific Springs, the back face of a modal double-faced card.
        Scenario::new("only transformed permanents you control count")
            .interaction(&[Card::InvasionOfErgamon, Card::InvasionOfDominaria])
            .battlefield(P0, &[MUTANT])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::InvasionOfErgamon).transformed(),
                    Permanent::new(Card::InvasionOfDominaria),
                    Permanent::new(Prop::Removal).transformed(),
                ],
            )
            .permanents(P1, &[Permanent::new(Card::InvasionOfErgamon).transformed()])
            .actions(&[ME.pt(MUTANT, 1, 5)]),
    ];
}
