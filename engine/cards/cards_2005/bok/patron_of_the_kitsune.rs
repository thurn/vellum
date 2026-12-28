// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron of the Kitsune {4}{W}{W}
//! Legendary Creature — Spirit, 5/6
//!
//! Fox offering (You may cast this spell any time you could cast an instant by sacrificing a Fox
//! and paying the difference in mana costs between this and the sacrificed Fox. Mana cost includes
//! color.)
//! Whenever a creature attacks, you may gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatronOfTheKitsune
    .casting(&[CastingOption::offering(&[CostPart::sacrifice(
        Filter::Subtype(Subtype::Fox),
    )])])
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Attacks,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&may(you(), &gain_life(you(), 1)))])
    .card();
