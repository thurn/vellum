// Generated from the card store by `just card header`: notes go below the end marker.
//! Portent {U}
//! Sorcery
//!
//! Look at the top three cards of target player's library, then put them back in any order. You may
//! have that player shuffle.
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const THEIR_LIBRARY: Players = Players::Target(SpecIx::new(0));

pub static CARD: CardDef = Printed::Portent
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::Dig {
                    player: you(),
                    library: Some(&THEIR_LIBRARY),
                    look: Amount::Fixed(3),
                    take: Taken::None,
                    top: 0,
                    top_optional: false,
                    rest: LibraryRest::Top,
                },
                may(you(), &shuffle(target_player())),
                delay(1),
            ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .card();
