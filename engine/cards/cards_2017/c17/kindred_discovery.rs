// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindred Discovery {3}{U}{U}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Whenever a creature you control of the chosen type enters or attacks, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};
const CHOSEN: Filter = Filter::All(&[Filter::CREATURE_OF_THE_CHOSEN_TYPE, yours()]);

pub static CARD: CardDef = Printed::KindredDiscovery
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::triggered(&const { Trigger::of(TriggerEvent::Enters, Subject::A(CHOSEN)) })
            .effect(&draw(you(), 1)),
        Ability::triggered(&const { Trigger::of(TriggerEvent::Attacks, Subject::A(CHOSEN)) })
            .effect(&draw(you(), 1))
            .in_paragraph_before(),
    ])
    .card();
