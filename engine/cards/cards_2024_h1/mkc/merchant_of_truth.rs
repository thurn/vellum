// Generated from the card store by `just card header`: notes go below the end marker.
//! Merchant of Truth {2}{W}{W}
//! Creature — Angel Detective, 2/5
//!
//! Flying
//! Whenever a nontoken creature you control dies, investigate.
//! Clues you control have exalted. (Whenever a creature you control attacks alone, that creature
//! gets +1/+1 until end of turn for each instance of exalted among permanents you control.)
// End of the generated card header.
// Provisional (unread 156ba3b576ff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MerchantOfTruth
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&investigate()),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Clue),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::exalted()])
    .card()
    .creating(&[&crate::tokens::CLUE]);
