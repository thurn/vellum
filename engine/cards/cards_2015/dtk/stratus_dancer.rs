// Generated from the card store by `just card header`: notes go below the end marker.
//! Stratus Dancer {1}{U}
//! Creature — Djinn Monk, 2/1
//!
//! Flying
//! Megamorph {1}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
//! When this creature is turned face up, counter target instant or sorcery spell.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StratusDancer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec {
            filter: instant_or_sorcery(),
            ..TargetSpec::spell()
        })
        .effect(&counter(target()))])
    .casting(&[CastingOption::Megamorph(Cost::mana(ManaCost::new(
        1,
        [0, 1, 0, 0, 0, 0],
    )))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DANCER: &str = Card::StratusDancer;
    const ISLAND: &str = Card::Island;
    const TURN_UP: Action = Action::TurnFaceUp {
        player: P0,
        card: DANCER,
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Stratus Dancer is cast face down for three mana")
            .hand(P0, &[DANCER])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.casts_face(DANCER, FaceIx::DOWN),
                Resolve,
                ME.face_down(DANCER, 1),
                ME.pt(DANCER, 2, 2),
                ME.tapped(ISLAND, 3),
            ]),
        Scenario::new("Turned face up in response to a sorcery, Stratus Dancer counters it")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(P0, &[Permanent::new(DANCER).face_down()])
            .battlefield(P0, &[ISLAND, ISLAND])
            .hand(P1, &[Prop::Sorcery])
            .battlefield(P1, &[Card::Plains, Prop::Vanilla])
            .actions(&[
                THEM.casts(Prop::Sorcery),
                THEM.targets(Prop::Vanilla),
                TURN_UP,
                ME.face_down(DANCER, 0),
                ME.counters(DANCER, CounterKind::PlusOne, 1),
                ME.pt(DANCER, 3, 2),
                ME.tapped(ISLAND, 2),
                THEM.has(Zone::Graveyard, Prop::Sorcery, 1),
                THEM.has(Zone::Library, Prop::Vanilla, 0),
                THEM.controls(Prop::Vanilla, 1),
                THEM.life(20),
            ]),
        Scenario::new("Turned face up with no spell on the stack, the trigger has no target")
            .permanents(P0, &[Permanent::new(DANCER).face_down()])
            .battlefield(P0, &[ISLAND, ISLAND])
            .actions(&[TURN_UP, ME.pt(DANCER, 3, 2), stack(0)]),
    ];
}
