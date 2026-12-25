// Generated from the card store by `just card header`: notes go below the end marker.
//! Auditore Ambush {2}{U}{B}
//! Sorcery
//!
//! Choose one or both —
//! • Return target creature to its owner's hand.
//! • Target player searches their library and/or graveyard for a card named Ezio, Blade of
//! Vengeance, reveals it, and puts it into their hand. If they search their library this way, they
//! shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuditoreAmbush
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(&return_to_hand(target()), &[TargetSpec::creature()]),
            Mode::new(
                &Effect::SearchZones {
                    searcher: target_player(),
                    owner: &target_player(),
                    zones: &[Zone::Library, Zone::Graveyard],
                    filter: Filter::Named("Ezio, Blade of Vengeance"),
                    count: Amount::Fixed(1),
                    found: Found::RevealToHand,
                    either: true,
                },
                &[TargetSpec::player()],
            ),
        ],
    ))])
    .card();
