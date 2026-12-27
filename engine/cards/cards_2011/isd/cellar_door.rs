// Generated from the card store by `just card header`: notes go below the end marker.
//! Cellar Door {2}
//! Artifact
//!
//! {3}, {T}: Target player puts the bottom card of their library into their graveyard. If it's a
//! creature card, you create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

// Token printings as made by: Cellar Door
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::CellarDoor
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                put_into_graveyard(bottom_of_library(
                    &Players::Target(SpecIx::new(0)),
                    &Amount::Fixed(1),
                )),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::CREATURE)),
                    &create_tokens(you(), &ZOMBIE, 1),
                ),
            ]))],
    )
    .card()
    .creating(&[&ZOMBIE]);
