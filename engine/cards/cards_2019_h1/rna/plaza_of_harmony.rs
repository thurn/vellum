// Generated from the card store by `just card header`: notes go below the end marker.
//! Plaza of Harmony
//! Land
//!
//! When this land enters, if you control two or more Gates, you gain 3 life.
//! {T}: Add {C}.
//! {T}: Add one mana of any type that a Gate you control could produce.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_GATE: Filter = Filter::All(&[Filter::Subtype(Subtype::Gate), yours()]);
static TERMS: [Term; 1] = [Term::could_produce(&YOUR_GATE)];

pub static CARD: CardDef = Printed::PlazaOfHarmony
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Gate),
                    yours(),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&gain_life(you(), 3)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(Cost::TAP, &TERMS),
    ])
    .card();
