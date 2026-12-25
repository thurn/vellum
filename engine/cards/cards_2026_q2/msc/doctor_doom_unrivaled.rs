// Generated from the card store by `just card header`: notes go below the end marker.
//! Doctor Doom, Unrivaled {2}{B}{B}
//! Legendary Creature — Human Sorcerer Villain, 4/4
//!
//! Lifelink
//! {T}: You draw a card and lose 1 life. Then if your library has no cards in it, you win the game.
//! (You win even if you have 0 life or didn't draw a card.)
// End of the generated card header.
// Provisional (unread 8bee6611081f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoctorDoomUnrivaled
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
        draw(you(), 1),
        lose_life(you(), 1),
        if_then(
            Condition::Compare(
                Amount::Count(&cards_in(Zone::Library, &Players::You, Filter::Any)),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            &win_game(you()),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[0])
        .joined(&[Join::And, Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();
