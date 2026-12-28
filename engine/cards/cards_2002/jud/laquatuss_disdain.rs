// Generated from the card store by `just card header`: notes go below the end marker.
//! Laquatus's Disdain {1}{U}
//! Instant
//!
//! Counter target spell cast from a graveyard.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaquatussDisdain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::CastFrom(Zone::Graveyard),
        ))
        .effect(&sequence(&[counter(target()), draw(you(), 1)]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DISDAIN: &str = Card::LaquatussDisdain;

    pub const SCENARIOS: &[Scenario] = &[
        // One Lava Dart was cast from a hand and one from a graveyard: only the second is a legal
        // target.
        Scenario::new("Laquatus's Disdain counters the spell cast from a graveyard alone")
            .interaction(&[Card::LavaDart])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Mountain])
            .hand(P0, &[DISDAIN, Card::LavaDart])
            .graveyard(P0, &[Card::LavaDart])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::LavaDart),
                ME.targets_player(THEM),
                Action::Cast {
                    player: P0,
                    card: Card::LavaDart,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.targets_player(THEM),
                ME.casts(DISDAIN),
                Resolve,
                stack(1),
                ME.has(Zone::Exile, Card::LavaDart, 1),
                Resolve,
                THEM.life(19),
            ]),
    ];
}
