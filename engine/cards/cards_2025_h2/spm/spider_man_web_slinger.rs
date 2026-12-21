// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man, Web-Slinger {2}{W}
//! Legendary Creature — Spider Human Hero, 3/3
//!
//! Web-slinging {W} (You may cast this spell for {W} if you also return a tapped creature you
//! control to its owner's hand.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderManWebSlinger
    .casting(&[CastingOption::keyed(CostKeyword::WebSlinging, mana("{W}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::OCTOPUS_TOKEN;

    const SPIDER: &str = Card::SpiderManWebSlinger;

    pub const SCENARIOS: &[Scenario] = &[
        // A tapped Grizzly Bears is returned to hand for the {W} cost.
        Scenario::new("cast for {W} returning a tapped creature to hand")
            .battlefield(P0, &[Card::Plains])
            .permanents(P0, &[Permanent::new(Card::GrizzlyBears).tapped()])
            .hand(P0, &[SPIDER])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SPIDER,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.controls(SPIDER, 1),
                ME.controls(Card::GrizzlyBears, 0),
                ME.has(Zone::Hand, Card::GrizzlyBears, 1),
                ME.tapped(Card::Plains, 1),
            ]),
        // An untapped creature can't be returned, so only the mana cost is offered, and one
        // Plains can't pay it: nothing but passing.
        Scenario::new("with no tapped creature, web-slinging is not offered")
            .battlefield(P0, &[Card::Plains])
            .battlefield(P0, &[Card::GrizzlyBears])
            .hand(P0, &[SPIDER])
            .actions(&[
                // Nothing can be cast, so the game goes straight to declaring attackers.
                ME.deciding(DecisionKind::Attacker, 2),
                ME.has(Zone::Hand, SPIDER, 1),
            ]),
        // A token that is returned to its owner's hand ceases to exist.
        Scenario::new("a tapped token returned for web-slinging ceases to exist")
            .interaction(&[Card::CrushOfTentacles])
            .battlefield(P0, &[Card::Plains])
            .permanents(P0, &[Permanent::token(OCTOPUS_TOKEN).tapped()])
            .hand(P0, &[SPIDER])
            .hand(P1, &[Card::CrushOfTentacles])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SPIDER,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.controls(SPIDER, 1),
                ME.controls(OCTOPUS_TOKEN, 0),
                ME.has_cards(Zone::Hand, 0),
            ]),
        // Paying {W} by untapping the only tapped creature with its {Q} mana ability leaves
        // no tapped creature to return for web-slinging, so web-slinging is not offered.
        Scenario::new("untapping the only tapped creature for {W} cannot pay web-slinging")
            .interaction(&[Card::PiliPala])
            .battlefield(P0, &[Card::Mountain, Card::Swamp])
            .permanents(P0, &[Permanent::new(Card::PiliPala).tapped()])
            .hand(P0, &[SPIDER])
            .actions(&[
                // Web-slinging is not offered and Pili-Pala is already tapped, so turn 1 passes
                // straight to P1's main phase.
                THEM.deciding(DecisionKind::Priority, 2),
                ME.has(Zone::Hand, SPIDER, 1),
            ]),
    ];
}
