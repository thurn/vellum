// Generated from the card store by `just card header`: notes go below the end marker.
//! New Generation's Technique {3}{G}
//! Sorcery
//!
//! Sneak {2}{G} (You may cast this spell for {2}{G} if you also return an unblocked attacker you
//! control to hand during the declare blockers step.)
//! Search your library for up to two basic land cards, put them onto the battlefield tapped, then
//! shuffle.
// End of the generated card header.
// Provisional (unread 1135655bfe21, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NewGenerationsTechnique
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
        ]),
        count: Amount::Fixed(2),
        found: Found::OntoBattlefieldTapped,
    })])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{2}{G}"))])
    .card();
