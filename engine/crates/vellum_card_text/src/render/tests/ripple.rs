//! Ripple's keyword line, against Coldsnap's Oracle text.

use super::{one_face, render};
use crate::prelude::{Ability, CardDef, Face, Types};

#[test]
fn ripple_renders_its_number_and_reminder() {
    static SURGE: CardDef = one_face(
        "Test Surge",
        &[Face::EMPTY
            .types(Types::INSTANT)
            .abilities(&[Ability::ripple(4)])],
    );
    assert_eq!(
        render(&SURGE),
        "Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. \
         You may cast spells with the same name as this spell from among those cards without \
         paying their mana costs. Put the rest on the bottom of your library.)"
    );
}
