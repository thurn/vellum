// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrogoyf {3}{R}
//! Creature — Lhurgoyf, */1+*
//!
//! Pyrogoyf's power is equal to the number of card types among cards in all graveyards and its
//! toughness is equal to that number plus 1.
//! Whenever this creature or another Lhurgoyf creature you control enters, that creature deals
//! damage equal to its power to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        creature(),
        Filter::Subtype(Subtype::Lhurgoyf),
        yours(),
    ])),
);

const CARD_TYPES: Amount = Amount::CardTypesAmong(&Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::Pyrogoyf
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&CARD_TYPES, &Amount::Plus(1, &CARD_TYPES))],
        }),
        Ability::triggered(&ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&damage_from(
                that_card(),
                &Recipients::target(SpecIx::new(0)),
                Amount::Power(that_card()),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
