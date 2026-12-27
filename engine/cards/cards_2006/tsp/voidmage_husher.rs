// Generated from the card store by `just card header`: notes go below the end marker.
//! Voidmage Husher {3}{U}
//! Creature — Human Wizard, 2/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, counter target activated ability. (Mana abilities can't be targeted.)
//! Whenever you cast a spell, you may return this creature to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidmageHusher
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::ActivatedAbility, Filter::Any))
            .effect(&counter(target())),
        Ability::triggered(&const { Trigger::casts(Players::You, Filter::Any) })
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
