// Generated from the card store by `just card header`: notes go below the end marker.
//! Kadena's Silencer {1}{U}
//! Creature — Snake Wizard, 2/1
//!
//! When this creature is turned face up, counter all abilities your opponents control.
//! Megamorph {1}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its megamorph cost and put a +1/+1 counter on it.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KadenasSilencer
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::TurnedFaceUp,
        vellum_card::Subject::This,
    ))
    .effect(&Effect::OnStack(StackEffect::CounterAbilities(
        Players::EachOpponent,
    )))])
    .casting(&[CastingOption::Megamorph(Cost::mana(mana("{1}{U}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SILENCER: &str = Card::KadenasSilencer;
    const TURN_UP: Action = Action::TurnFaceUp {
        player: P0,
        card: SILENCER,
    };

    pub const SCENARIOS: &[Scenario] = &[
        // Portable Hole's trigger would exile the face-down Silencer if it resolved.
        Scenario::new("Turned face up in response, it counters an opponent's ability")
            .seats(3)
            .permanents(P0, &[Permanent::new(SILENCER).face_down()])
            .battlefield(P0, &[Card::Island, Card::Island])
            .hand(P1, &[Prop::Artifact])
            .battlefield(P1, &[Card::Plains])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Prop::Artifact),
                Resolve,
                stack(1),
                THEM.passes(),
                TURN_UP,
                stack(0),
                ME.controls(SILENCER, 1),
            ]),
    ];
}
