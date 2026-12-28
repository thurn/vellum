// Generated from the card store by `just card header`: notes go below the end marker.
//! Starfleet Academy
//! Legendary Land
//!
//! {T}: Add {C}.
//! Federation — {5}, {T}: Choose a color. Add an amount of mana of that color equal to the number
//! of creature types among non-Borg creatures you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarfleetAcademy
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{5}"), &[CostPart::TAP]),
            &[Term::counted_of_one_color(Amount::CreatureTypesOf(
                permanents(Filter::All(&[
                    creature(),
                    yours(),
                    Filter::Not(&Filter::Subtype(Subtype::Borg)),
                ])),
            ))],
        ),
    ])
    .wordings(&[Wording::of(1).chooses_the_color()])
    .flavor_words(&[FlavorWord::new(1, "Federation")])
    .card();
