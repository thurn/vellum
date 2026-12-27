// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulamog, the Infinite Gyre {11}
//! Legendary Creature — Eldrazi, 10/10
//!
//! When you cast this spell, destroy target permanent.
//! Indestructible
//! Annihilator 4 (Whenever this creature attacks, defending player sacrifices four permanents of
//! their choice.)
//! When Ulamog is put into a graveyard from anywhere, its owner shuffles their graveyard into their
//! library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OWNER: Players = owner_of(Objects::This);
pub static CARD: CardDef = Printed::UlamogTheInfiniteGyre
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&destroy(target())),
        Ability::annihilator(4),
        Ability::triggered(&Trigger::put_into_graveyard(Players::EachPlayer, None))
            .in_graveyard()
            .effect(&shuffle_into(OWNER, graveyard_of(&OWNER))),
    ])
    .card();
