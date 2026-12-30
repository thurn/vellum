// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrap Mastery {3}{R}{R}
//! Sorcery
//!
//! Each player exiles all artifact cards from their graveyard, then sacrifices all artifacts they
//! control, then puts all cards they exiled this way onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACTS: Filter = Filter::Types(Types::ARTIFACT);

pub static CARD: CardDef = Printed::ScrapMastery
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &exile_linked(cards_in(Zone::Graveyard, &that_player(), ARTIFACTS)),
        ),
        for_each_player(
            each_player(),
            &sacrifice(permanents_controlled_by(&that_player(), ARTIFACTS)),
        ),
        // Each exiled card was exiled from its owner's graveyard, so putting them all onto the
        // battlefield under their owners' control is the same as each player putting the ones
        // they exiled.
        put_onto_battlefield(&PutOnto {
            objects: exiled_with_this(),
            under: None,
            tapped: false,
            linked: true,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
    ]))])
    .card();
