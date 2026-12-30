// Generated from the card store by `just card header`: notes go below the end marker.
//! Tariel, Reckoner of Souls {4}{R}{W}{B}
//! Legendary Creature — Angel, 4/7
//!
//! Flying, vigilance
//! {T}: Choose a creature card at random from target opponent's graveyard. Put that card onto the
//! battlefield under your control.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TarielReckonerOfSouls
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::TAP]))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose_at_random(cards_in(Zone::Graveyard, &target_player(), creature())),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ]))])
    .card();
