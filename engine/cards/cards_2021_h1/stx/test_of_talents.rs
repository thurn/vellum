// Generated from the card store by `just card header`: notes go below the end marker.
//! Test of Talents {1}{U}
//! Instant
//!
//! Counter target instant or sorcery spell. Search its controller's graveyard, hand, and library
//! for any number of cards with the same name as that spell and exile them. That player shuffles,
//! then draws a card for each card exiled from their hand this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_SPELL: Objects = target();

pub static CARD: CardDef = Printed::TestOfTalents
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&sequence(&[
            counter(THAT_SPELL),
            search_zones(
                you(),
                &Players::ControllerOf(THAT_SPELL),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::SameNameAs(&THAT_SPELL),
                Found::ExileCounting { from: Zone::Hand },
            ),
            Effect::Draw {
                player: Players::ControllerOf(THAT_SPELL),
                count: Amount::ThatMany,
            },
        ]))])
    .card();
