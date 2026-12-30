// Generated from the card store by `just card header`: notes go below the end marker.
//! Death by Dragons {4}{R}{R}
//! Sorcery
//!
//! Each player other than target player creates a 5/5 red Dragon creature token with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DeathByDragons
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&create_tokens(
            each_player_other_than(&target_player()),
            &DRAGON,
            1,
        ))])
    .card()
    .creating(&[&DRAGON]);
