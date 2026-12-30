// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorched Ruins
//! Land
//!
//! If this land would enter, sacrifice two untapped lands instead. If you do, put this land onto
//! the battlefield. If you don't, put it into its owner's graveyard.
//! {T}: Add {C}{C}{C}{C}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScorchedRuins
    .abilities(&[
        Ability::replacing(&Replacement::enters_unless(&CostPart::sacrifice_n(
            Filter::All(&[Filter::Types(Types::LAND), Filter::Not(&Filter::Tapped)]),
            2,
        ))),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 4)),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .card();
