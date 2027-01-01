// Generated from the card store by `just card header`: notes go below the end marker.
//! Nine-Lives Familiar {1}{B}{B}
//! Creature — Cat, 1/1
//!
//! This creature enters with eight revival counters on it if you cast it.
//! When this creature dies, if it had a revival counter on it, return it to the battlefield with
//! one fewer revival counter on it at the beginning of the next end step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If it had a revival counter on it", as it last existed on the battlefield.
static HAD_REVIVAL: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Revival),
    Comparison::AtLeast,
    Amount::Fixed(1),
);
/// "Return it to the battlefield with one fewer revival counter on it": than it had as it died.
/// The text names no controller, so it enters under yours, not its owner's (CR 110.2a).
static RETURN: PutOnto = PutOnto {
    objects: carried_object(),
    under: Some(Players::You),
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[(
        CounterKind::Revival,
        Amount::Difference(&Amount::Carried, &Amount::Fixed(1)),
    )],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::NineLivesFamiliar
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Revival,
            &Amount::Fixed(8),
        ))
        .only_if(&Condition::Cast(Objects::This)),
        Ability::triggered(&Trigger::DIES)
            .only_if(&HAD_REVIVAL)
            .effect(&delay_carrying_with(
                2,
                Amount::Counters(Objects::This, CounterKind::Revival),
                Objects::TriggeredOnIn(Zone::Graveyard),
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&put_onto_battlefield(&RETURN)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FAMILIAR: &str = Card::NineLivesFamiliar;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Nine-Lives Familiar taken as a spell was not cast by its controller")
                .interaction(&[Card::Aethersnatch, Card::Murder])
                .battlefield(P0, &[Card::Swamp; 6])
                .battlefield(P1, &[Card::Island; 6])
                .hand(P0, &[FAMILIAR, Card::Murder])
                .hand(P1, &[Card::Aethersnatch])
                .actions(&[
                    ME.casts(FAMILIAR),
                    THEM.casts(Card::Aethersnatch),
                    Resolve,
                    THEM.controls(FAMILIAR, 1),
                    ME.casts(Card::Murder),
                    Resolve,
                    ME.has(Zone::Graveyard, FAMILIAR, 1),
                    advance_to(1, TurnStep::End),
                    THEM.controls(FAMILIAR, 0),
                    ME.has(Zone::Graveyard, FAMILIAR, 1),
                ]),
        ];
}
