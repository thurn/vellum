// Generated from the card store by `just card header`: notes go below the end marker.
//! Quash {2}{U}{U}
//! Instant
//!
//! Counter target instant or sorcery spell. Search its controller's graveyard, hand, and library
//! for all cards with the same name as that spell and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::TargetKind;

const THAT_SPELL: Objects = target();

pub static CARD: CardDef = Printed::Quash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&sequence(&[
            counter(THAT_SPELL),
            search_zones(
                you(),
                &Players::ControllerOf(THAT_SPELL),
                &[Zone::Graveyard, Zone::Hand, Zone::Library],
                Filter::SameNameAs(&THAT_SPELL),
                Found::ExileAll,
            ),
        ]))])
    .card();
