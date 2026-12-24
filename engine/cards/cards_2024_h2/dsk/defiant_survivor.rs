// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiant Survivor {2}{G}
//! Creature — Human Survivor, 3/2
//!
//! Survival — At the beginning of your second main phase, if this creature is tapped, manifest
//! dread. (Look at the top two cards of your library. Put one onto the battlefield face down as a
//! 2/2 creature and the other into your graveyard. Turn it face up any time for its mana cost if
//! it's a creature card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefiantSurvivor
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .effect(&manifest_dread(you())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();
