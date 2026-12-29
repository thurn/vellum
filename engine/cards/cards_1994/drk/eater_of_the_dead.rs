// Generated from the card store by `just card header`: notes go below the end marker.
//! Eater of the Dead {4}{B}
//! Creature — Horror, 3/4
//!
//! {0}: If this creature is tapped, exile target creature card from a graveyard and untap this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EaterOfTheDead
    .abilities(&[Ability::activated(Cost::mana(mana("{0}")))
        .target(&TargetSpec::graveyard_card(creature()))
        .effect(&if_then(
            Condition::Is(this(), Filter::Tapped),
            &sequence(&[exile(target()), Effect::Untap(this())]),
        ))])
    .card();
