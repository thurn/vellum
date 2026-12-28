// Generated from the card store by `just card header`: notes go below the end marker.
//! One Dozen Eyes {5}{G}
//! Sorcery
//!
//! Choose one —
//! • Create a 5/5 green Beast creature token.
//! • Create five 1/1 green Insect creature tokens.
//! Entwine {G}{G}{G} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spawning Grounds
static BEAST: CardDef = Token::BeastTokenG55.card();
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::OneDozenEyes
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&create_tokens(you(), &BEAST, 1), &[]),
        Mode::new(&create_tokens(you(), &INSECT, 5), &[]),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{G}{G}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&BEAST, &INSECT]);
