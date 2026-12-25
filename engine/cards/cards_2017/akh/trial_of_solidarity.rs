// Generated from the card store by `just card header`: notes go below the end marker.
//! Trial of Solidarity {2}{W}
//! Enchantment
//!
//! When this enchantment enters, creatures you control get +2/+1 and gain vigilance until end of
//! turn.
//! When a Cartouche you control enters, return this enchantment to its owner's hand.
// End of the generated card header.
// Provisional (unread f47cc7065683, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Cartouche),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TrialOfSolidarity
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&TRIGGER_0).effect(&return_to_hand(this())),
    ])
    .card();
