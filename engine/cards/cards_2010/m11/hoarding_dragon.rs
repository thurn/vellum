// Generated from the card store by `just card header`: notes go below the end marker.
//! Hoarding Dragon {3}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying
//! When this creature enters, you may search your library for an artifact card, exile it, then
//! shuffle.
//! When this creature dies, you may put the exiled card into its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SEARCH: Effect = search(you(), Filter::Types(Types::ARTIFACT), Found::ExileWithThis);
static RETURN: Effect = Effect::ReturnToHand(exiled_with_this());

pub static CARD: CardDef = Printed::HoardingDragon
    .abilities(&[
        when_enters(&may(you(), &SEARCH)),
        Ability::triggered(&Trigger::DIES).effect(&may(you(), &RETURN)),
    ])
    .keywords(Keywords::FLYING)
    .card();
