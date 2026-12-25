// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska's Scorn {2}{B}{B}
//! Sorcery
//!
//! Target opponent loses 4 life. You may search your library and/or graveyard for a card named
//! Vraska, Scheming Gorgon, reveal it, and put it into your hand. If you search your library this
//! way, shuffle.
// End of the generated card header.
// Provisional (unread 6fcbdaef3d6f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VraskasScorn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 4),
            may(
                you(),
                &Effect::SearchZones {
                    searcher: Players::You,
                    owner: &Players::You,
                    zones: &[Zone::Library, Zone::Graveyard],
                    filter: Filter::Named("Vraska, Scheming Gorgon"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card();
