// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldevi Excavations
//! Land
//!
//! If this land would enter, sacrifice an untapped Island instead. If you do, put this land onto
//! the battlefield. If you don't, put it into its owner's graveyard.
//! {T}: Add {C}{U}.
//! {1}, {T}: Scry 1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldeviExcavations
    .abilities(&[
        Ability::replacing(&Replacement::enters_unless(&CostPart::sacrifice(
            Filter::All(&[
                Filter::Subtype(Subtype::Island),
                Filter::Not(&Filter::Tapped),
            ]),
        ))),
        Ability::mana_of(
            Cost::TAP,
            &[
                Term::of(ManaColor::Colorless, 1),
                Term::one(ManaColor::Blue),
            ],
        ),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&scry(you(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
