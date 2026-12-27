// Generated from the card store by `just card header`: notes go below the end marker.
//! Falling Star {2}{R}
//! Sorcery
//!
//! Flip Falling Star onto the playing area from a height of at least one foot. Falling Star deals 3
//! damage to each creature it lands on. Tap all creatures dealt damage by Falling Star. If Falling
//! Star doesn't turn completely over at least once during the flip, it has no effect.
// End of the generated card header.

use crate::prelude::*;

/// Every permanent has a place on the mat, so this is every creature touched.
const LANDED_ON: Objects = matching(&those(), creature());

pub static CARD: CardDef = Printed::FallingStar
    .abilities(&[Ability::spell().effect(&Effect::Throw(&Throw {
        onto: Filter::Any,
        hit: &[
            Effect::DealDamage {
                to: Recipients::Permanents(LANDED_ON),
                amount: Amount::Fixed(3),
            },
            // `Those` are now the creatures that were dealt damage.
            Effect::Tap(those()),
        ],
    }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use vellum_card::throw::Release;

    use crate::prelude::*;

    const STAR: &str = Card::FallingStar;
    const WURM: &str = Card::CrawWurm;
    const KNIGHT: &str = Card::SilverKnight;
    const ELK: &str = Prop::Vanilla;
    const WOLF: &str = Prop::GreenWhiteCreature;

    /// At 500 mm/s the card makes exactly one turn and lands at the center of
    /// the mat.
    const CENTER: Release = Release {
        x: 0,
        y: 7500,
        vx: 0,
        vy: -500,
        yaw: 0,
    };

    /// Stops the game in the turn of the cast: with nothing left to answer it would go on to
    /// the opponent's untap step.
    const AFTER: Action = advance_to(1, TurnStep::PostcombatMain);

    const READY: Scenario = Scenario::new("Ready to flip")
        .hand(P0, &[STAR])
        .battlefield(P0, &[Card::Mountain; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        READY
            .titled("Three mana cast the sorcery, which can be countered")
            .hand(P1, &[Card::Counterspell])
            .battlefield(P1, &[Card::Island; 2])
            .actions(&[
                ME.casts(STAR),
                THEM.casts(Card::Counterspell),
                AFTER,
                ME.tapped(Card::Mountain, 3),
                ME.has(Zone::Graveyard, STAR, 1),
            ]),
        READY
            .titled("The flip hits two neighbors, killing one and tapping the other")
            .interaction(&[WURM])
            .battlefield(P1, &[WOLF, WURM])
            .throws(&[CENTER])
            .actions(&[
                ME.casts(STAR),
                Resolve,
                ME.chooses_player(THEM),
                ME.picks(WOLF),
                ME.chooses_number(0),
                AFTER,
                THEM.has(Zone::Graveyard, WOLF, 1),
                THEM.controls(WURM, 1),
                THEM.tapped(WURM, 1),
                ME.has(Zone::Graveyard, STAR, 1),
            ]),
        READY
            .titled("A sideways flip hits three neighbors")
            .interaction(&[WURM])
            .battlefield(P1, &[WOLF, WURM, ELK])
            .throws(&[Release {
                yaw: 90_000,
                ..CENTER
            }])
            .actions(&[
                ME.casts(STAR),
                Resolve,
                ME.chooses_player(THEM),
                ME.picks(WURM),
                ME.chooses_number(0),
                AFTER,
                THEM.has(Zone::Graveyard, WOLF, 1),
                THEM.has(Zone::Graveyard, ELK, 1),
                THEM.tapped(WURM, 1),
            ]),
        READY
            .titled("A creature whose damage is prevented is not tapped")
            .interaction(&[WURM, KNIGHT])
            .battlefield(P1, &[KNIGHT, WURM])
            .throws(&[CENTER])
            .actions(&[
                ME.casts(STAR),
                Resolve,
                ME.chooses_player(THEM),
                ME.picks(KNIGHT),
                ME.chooses_number(0),
                AFTER,
                THEM.controls(KNIGHT, 1),
                THEM.tapped(KNIGHT, 0),
                THEM.tapped(WURM, 1),
            ]),
        READY
            .titled("A flip that lands on nothing damages no creature")
            .interaction(&[WURM])
            .battlefield(P1, &[WOLF, WURM])
            .throws(&[Release {
                x: 100_000,
                ..CENTER
            }])
            .actions(&[
                ME.casts(STAR),
                Resolve,
                ME.chooses_player(THEM),
                ME.picks(WOLF),
                ME.chooses_number(0),
                AFTER,
                THEM.controls(WOLF, 1),
                THEM.tapped(WURM, 0),
                ME.has(Zone::Graveyard, STAR, 1),
            ]),
        READY
            .titled("An incomplete flip has no effect")
            .interaction(&[WURM])
            .battlefield(P1, &[WOLF, WURM])
            .throws(&[Release { vy: -499, ..CENTER }])
            .actions(&[
                ME.casts(STAR),
                Resolve,
                ME.chooses_player(THEM),
                ME.picks(WOLF),
                ME.chooses_number(0),
                AFTER,
                THEM.controls(WOLF, 1),
                THEM.tapped(WURM, 0),
                ME.has(Zone::Graveyard, STAR, 1),
            ]),
    ];
}
