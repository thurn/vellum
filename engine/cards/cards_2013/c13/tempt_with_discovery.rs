// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempt with Discovery {3}{G}
//! Sorcery
//!
//! Tempting offer — Search your library for a land card and put it onto the battlefield. Each
//! opponent may search their library for a land card and put it onto the battlefield. For each
//! opponent who searches a library this way, search your library for a land card and put it onto
//! the battlefield. Then each player who searched a library this way shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemptWithDiscovery
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), land(), Found::OntoBattlefieldWithoutShuffle),
        offer_each(
            each_opponent(),
            &search(that_player(), land(), Found::OntoBattlefieldWithoutShuffle),
            &search(you(), land(), Found::OntoBattlefieldWithoutShuffle),
        ),
        shuffle_searchers(),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Tempting offer")])
    .card();
