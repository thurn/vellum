// Generated from the card store by `just card header`: notes go below the end marker.
//! Voidmage Prodigy {U}{U}
//! Creature — Human Wizard, 2/1
//!
//! {U}{U}, Sacrifice a Wizard: Counter target spell.
//! Morph {U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft b363be9502b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidmageProdigy
    .abilities(&[Ability::activated(Cost::of(
        mana("{U}{U}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Wizard))],
    ))
    .target(&TargetSpec::spell())
    .effect(&counter(target()))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}")))])
    .card();
