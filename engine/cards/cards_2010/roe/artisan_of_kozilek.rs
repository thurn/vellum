// Generated from the card store by `just card header`: notes go below the end marker.
//! Artisan of Kozilek {9}
//! Creature — Eldrazi, 10/9
//!
//! When you cast this spell, you may return target creature card from your graveyard to the
//! battlefield.
//! Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of
//! their choice.)
// End of the generated card header.
// Provisional (unread 8b16caf6c5f3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtisanOfKozilek
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&may(you(), &return_to_battlefield(target()))),
        Ability::annihilator(2),
    ])
    .card();
