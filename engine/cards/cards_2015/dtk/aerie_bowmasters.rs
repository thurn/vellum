// Generated from the card store by `just card header`: notes go below the end marker.
//! Aerie Bowmasters {2}{G}{G}
//! Creature — Dog Archer, 3/4
//!
//! Reach (This creature can block creatures with flying.)
//! Megamorph {5}{G} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AerieBowmasters
    .keywords(Keywords::REACH)
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{5}{G}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOWMASTERS: &str = Card::AerieBowmasters;

    pub const SCENARIOS: &[Scenario] = &[
        // Turning Aerie Bowmasters face up for its megamorph cost is a special action that does
        // not use the stack, so it immediately becomes a 4/5 and survives Lightning Bolt.
        Scenario::new("Turning Aerie Bowmasters face up for megamorph does not use the stack")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Forest; 9])
            .hand(P0, &[BOWMASTERS])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.casts_face(BOWMASTERS, FaceIx::DOWN),
                Resolve,
                ME.face_down(BOWMASTERS, 1),
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(BOWMASTERS),
                Action::TurnFaceUp {
                    player: P0,
                    card: BOWMASTERS,
                },
                stack(1),
                ME.face_down(BOWMASTERS, 0),
                ME.counters(BOWMASTERS, CounterKind::PlusOne, 1),
                ME.pt(BOWMASTERS, 4, 5),
                Resolve,
                ME.controls(BOWMASTERS, 1),
            ]),
        // A manifested Aerie Bowmasters turned face up for its mana cost (not its megamorph cost)
        // does not get a +1/+1 counter.
        Scenario::new(
            "Manifested Aerie Bowmasters turned face up for its mana cost gets no counter",
        )
        .interaction(&[Card::WhisperwoodElemental])
        .permanents(
            P0,
            &[
                Permanent::new(Card::WhisperwoodElemental).sick(),
                Permanent::new(Card::Forest),
                Permanent::new(Card::Forest),
                Permanent::new(Card::Forest),
                Permanent::new(Card::Forest),
            ],
        )
        .library(P0, &[BOWMASTERS, Card::Forest])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.face_down(BOWMASTERS, 1),
            Action::TurnFaceUp {
                player: P0,
                card: BOWMASTERS,
            },
            ME.face_down(BOWMASTERS, 0),
            ME.counters(BOWMASTERS, CounterKind::PlusOne, 0),
            ME.pt(BOWMASTERS, 3, 4),
        ]),
    ];
}
