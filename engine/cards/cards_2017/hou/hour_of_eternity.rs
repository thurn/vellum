// Generated from the card store by `just card header`: notes go below the end marker.
//! Hour of Eternity {X}{X}{U}{U}{U}
//! Sorcery
//!
//! Exile X target creature cards from your graveyard. For each card exiled this way, create a token
//! that's a copy of that card, except it's a 4/4 black Zombie.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HourOfEternity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::GraveyardCard,
            Filter::All(&[creature(), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_copy_except(you(), those(), ExceptIx::new(0)),
        ]))])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(4, 4),
        CopyChange::Colors(vellum_card::ColorWords::new(Colors::BLACK)),
        CopyChange::CreatureType(Subtype::Zombie),
    ])])
    .card();
