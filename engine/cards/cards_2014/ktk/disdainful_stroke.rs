// Generated from the card store by `just card header`: notes go below the end marker.
//! Disdainful Stroke {1}{U}
//! Instant
//!
//! Counter target spell with mana value 4 or greater.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisdainfulStroke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, mana_value_at_least(4)))
        .effect(&counter(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STROKE: &str = Card::DisdainfulStroke;
    const CANNOT_CAST: Action = Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card: STROKE,
        available: false,
    });

    const fn response(
        name: &'static str,
        hand: &'static [&'static str],
        lands: &'static [&'static str],
    ) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[STROKE, Prop::Instant])
            .battlefield(P0, &[Card::Island; 2])
            .hand(P1, hand)
            .battlefield(P1, lands)
    }

    pub const SCENARIOS: &[Scenario] = &[
        response(
            "Disdainful Stroke counters a spell with mana value four",
            &[Prop::Planeswalker],
            &[Card::Island; 4],
        )
        .actions(&[
            THEM.casts(Prop::Planeswalker),
            ME.casts(STROKE),
            THEM.has(Zone::Graveyard, Prop::Planeswalker, 1),
        ]),
        response(
            "Disdainful Stroke cannot target a spell with mana value three",
            &[Prop::Flier],
            &[Card::Plains; 3],
        )
        .actions(&[
            THEM.casts(Prop::Flier),
            CANNOT_CAST,
            ME.passes(),
            THEM.controls(Prop::Flier, 1),
        ]),
        response(
            "Disdainful Stroke counts the chosen X of a spell on the stack",
            &[Card::EndlessOne],
            &[Card::Island; 4],
        )
        .interaction(&[Card::EndlessOne])
        .actions(&[
            THEM.casts(Card::EndlessOne),
            THEM.x(4),
            ME.casts(STROKE),
            THEM.has(Zone::Graveyard, Card::EndlessOne, 1),
        ]),
        response(
            "Disdainful Stroke cannot target a face-down Exalted Angel",
            &[Card::ExaltedAngel],
            &[Card::Plains; 3],
        )
        .interaction(&[Card::ExaltedAngel])
        .actions(&[
            THEM.casts_face(Card::ExaltedAngel, FaceIx::DOWN),
            CANNOT_CAST,
            ME.passes(),
            THEM.face_down(Card::ExaltedAngel, 1),
        ]),
    ];
}
