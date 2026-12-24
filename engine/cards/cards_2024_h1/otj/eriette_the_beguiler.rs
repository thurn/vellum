// Generated from the card store by `just card header`: notes go below the end marker.
//! Eriette, the Beguiler {1}{W}{U}{B}
//! Legendary Creature — Human Warlock, 4/4
//!
//! Lifelink
//! Whenever an Aura you control becomes attached to a nonland permanent an opponent controls with
//! mana value less than or equal to that Aura's mana value, gain control of that permanent for as
//! long as that Aura is attached to it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_AURA: Objects = Objects::Carried;

pub static CARD: CardDef = Printed::ErietteTheBeguiler
    .keywords(Keywords::LIFELINK)
    .abilities(
        &[Ability::triggered(&Trigger::becomes_attached_to_no_greater(
            vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Aura), yours()])),
            &Filter::All(&[nonland(), Filter::Whose(&Players::EachOpponent)]),
        ))
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::Control],
            Duration::WhileAttachedToIt(&THAT_AURA),
        ))],
    )
    .card();
