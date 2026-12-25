// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravedig {1}{B}
//! Sorcery
//!
//! Choose one —
//! • Target player creates a 2/2 black Zombie creature token.
//! • Return target creature card from your graveyard to your hand.
//! Entwine {2} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

// Token printings as made by: Gravedig
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::Gravedig
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &create_tokens(Players::Target(SpecIx::new(0)), &ZOMBIE, 1),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
            ]))],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ZOMBIE]);
