// Generated from the card store by `just card header`: notes go below the end marker.
//! Vodalian War Machine {1}{U}{U}
//! Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! Tap an untapped Merfolk you control: This creature can attack this turn as though it didn't have
//! defender.
//! Tap an untapped Merfolk you control: This creature gets +2/+1 until end of turn.
//! When this creature dies, destroy all Merfolk tapped this turn to pay for its abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

const TAP_A_MERFOLK: Cost = Cost::of_parts(&[CostPart::Chosen(
    CostAction::Tap,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Subtype(Subtype::Merfolk),
            Filter::Whose(&Players::You),
        ]),
        other: false,
        measure: Measure::Count(1),
    },
)]);

pub static CARD: CardDef = Printed::VodalianWarMachine
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(TAP_A_MERFOLK).effect(&Effect::ChangeRule {
            rule: &attack_despite_defender(Objects::This),
            duration: Duration::EndOfTurn,
        }),
        Ability::activated(TAP_A_MERFOLK).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES).effect(&destroy(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Merfolk),
            Filter::TappedToPayForThis,
        ])))),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
