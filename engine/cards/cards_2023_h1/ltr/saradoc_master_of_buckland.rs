// Generated from the card store by `just card header`: notes go below the end marker.
//! Saradoc, Master of Buckland {3}{W}
//! Legendary Creature — Halfling Citizen, 2/4
//!
//! Whenever Saradoc or another nontoken creature you control with power 2 or less enters, create a
//! 1/1 white Halfling creature token.
//! Tap two other untapped Halflings you control: Saradoc gets +2/+0 and gains lifelink until end of
//! turn.
// End of the generated card header.
// Provisional (unread a97f258d3ef2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Saradoc, Master of Buckland
use vellum_card::cost::{Chosen, Measure};
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
);
static HALFLING: CardDef = Token::HalflingToken.card();

pub static CARD: CardDef = Printed::SaradocMasterOfBuckland
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &HALFLING, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Halfling),
                    Filter::Whose(&Players::You),
                    Filter::Not(&Filter::Tapped),
                ]),
                other: true,
                measure: Measure::Count(2),
            },
        )]))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&HALFLING]);
