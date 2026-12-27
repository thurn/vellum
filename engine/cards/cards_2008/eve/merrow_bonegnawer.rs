// Generated from the card store by `just card header`: notes go below the end marker.
//! Merrow Bonegnawer {B}
//! Creature — Merfolk Rogue, 1/1
//!
//! {T}: Target player exiles a card from their graveyard.
//! Whenever you cast a black spell, you may untap this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MerrowBonegnawer
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                choose(
                    target_player(),
                    cards_in(Zone::Graveyard, &target_player(), Filter::Any),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                exile(those()),
            ])),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLACK)))
            .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
