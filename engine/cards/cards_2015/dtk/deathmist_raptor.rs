// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathmist Raptor {1}{G}{G}
//! Creature — Dinosaur Beast, 3/3
//!
//! Deathtouch
//! Whenever a permanent you control is turned face up, you may return this card from your graveyard
//! to the battlefield face up or face down.
//! Megamorph {4}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DeathmistRaptor
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::TurnedFaceUp,
        Subject::A(yours()),
    ))
    .in_graveyard()
    .effect(&may(
        you(),
        &Effect::Choice(ChoiceEffect::ReturnEitherFace(this())),
    ))])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{4}{G}")))])
    .card();
