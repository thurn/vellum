// Generated from the card store by `just card header`: notes go below the end marker.
//! Quistis Trepe {2}{U}
//! Legendary Creature — Human Wizard, 2/2
//!
//! Blue Magic — When Quistis Trepe enters, you may cast target instant or sorcery card from a
//! graveyard, and mana of any type can be spent to cast that spell. If that spell would be put into
//! a graveyard, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuistisTrepe
    .abilities(&[when_enters(&may_cast_on(
        you(),
        target(),
        &const { CastTerms::PLAIN.any_mana().exiled_instead() },
    ))
    .target(&TargetSpec::graveyard_card(Filter::Types(
        Types::INSTANT.union(Types::SORCERY),
    )))])
    .card();
