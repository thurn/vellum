// Generated from the card store by `just card header`: notes go below the end marker.
//! Hidden Dragonslayer {1}{W}
//! Creature — Human Warrior, 2/1
//!
//! Lifelink
//! Megamorph {2}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, destroy target creature with power 4 or greater an
//! opponent controls.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiddenDragonslayer
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::PowerAtLeast(4),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{2}{W}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLAYER: &str = Card::HiddenDragonslayer;
    const PLAINS: &str = Card::Plains;
    const ANGLER: &str = Card::GurmagAngler;
    const CAST_DOWN: Action = ME.casts_face(SLAYER, FaceIx::DOWN);
    const TURN_UP: Action = Action::TurnFaceUp {
        player: P0,
        card: SLAYER,
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Turned face up, it gets a counter and destroys a creature with power 4 or more",
        )
        .interaction(&[ANGLER])
        .hand(P0, &[SLAYER])
        .battlefield(P0, &[PLAINS; 6])
        .battlefield(P1, &[ANGLER, Prop::GreenWhiteCreature])
        .actions(&[
            CAST_DOWN,
            Resolve,
            TURN_UP,
            ME.face_down(SLAYER, 0),
            ME.counters(SLAYER, CounterKind::PlusOne, 1),
            ME.pt(SLAYER, 3, 2),
            ME.tapped(PLAINS, 6),
            Resolve,
            THEM.has(Zone::Graveyard, ANGLER, 1),
            THEM.controls(Prop::GreenWhiteCreature, 1),
        ]),
        Scenario::new(
            "Turned face up with no creature of power 4 or more, its trigger has no target",
        )
        .hand(P0, &[SLAYER])
        .battlefield(P0, &[PLAINS; 6])
        .battlefield(P1, &[Prop::GreenWhiteCreature])
        .actions(&[
            CAST_DOWN,
            Resolve,
            TURN_UP,
            ME.pt(SLAYER, 3, 2),
            stack(0),
            THEM.controls(Prop::GreenWhiteCreature, 1),
        ]),
        Scenario::new("It is cast face down for three mana")
            .hand(P0, &[SLAYER])
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
            .actions(&[
                ME.casts_face(SLAYER, FaceIx::DOWN),
                Resolve,
                ME.face_down(SLAYER, 1),
                ME.pt(SLAYER, 2, 2),
                ME.tapped(PLAINS, 3),
            ]),
    ];
}
