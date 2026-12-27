// Generated from the card store by `just card header`: notes go below the end marker.
//! Eternal Scourge {3}
//! Creature — Eldrazi Horror, 3/3
//!
//! You may cast this card from exile.
//! When this creature becomes the target of a spell or ability an opponent controls, exile this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EternalScourge
    .casting(&[CastingOption::FromExile])
    .abilities(&[Ability::triggered(
        &const { Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY.whose(Players::EachOpponent) },
    )
    .effect(&exile(this()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCOURGE: &str = Card::EternalScourge;
    const SHOCK: &str = Card::Shock;
    const NEIGHBOR: &str = Prop::Vanilla;

    /// The scourge's controller can do nothing at first, so the opponent is asked to act first.
    const THEIR_SHOCK: Scenario = Scenario::setup()
        .interaction(&[SHOCK])
        .battlefield(P0, &[SCOURGE, NEIGHBOR])
        .battlefield(P1, &[Card::Mountain])
        .hand(P1, &[SHOCK]);

    pub const SCENARIOS: &[Scenario] = &[
        THEIR_SHOCK
            .titled("Eternal Scourge is exiled as an opponent's spell targets it and is cast again")
            .battlefield(
                P0,
                &[SCOURGE, NEIGHBOR, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                THEM.casts(SHOCK),
                THEM.targets(SCOURGE),
                // The trigger exiles it before Shock, which then has no target.
                Resolve,
                stack(0),
                ME.has(Zone::Exile, SCOURGE, 1),
                THEM.has(Zone::Graveyard, SHOCK, 1),
                ME.casts(SCOURGE),
                Resolve,
                ME.controls(SCOURGE, 1),
                ME.has(Zone::Exile, SCOURGE, 0),
            ]),
        THEIR_SHOCK
            .titled("Eternal Scourge stays as an opponent's spell targets its neighbor")
            .actions(&[
                THEM.casts(SHOCK),
                THEM.targets(NEIGHBOR),
                THEM.has(Zone::Graveyard, SHOCK, 1),
                ME.controls(SCOURGE, 1),
            ]),
        Scenario::setup()
            .titled("Eternal Scourge stays as its own controller's spell targets it")
            .interaction(&[SHOCK])
            .battlefield(P0, &[SCOURGE, Card::Mountain])
            .hand(P0, &[SHOCK])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets(SCOURGE),
                stack(1),
                Resolve,
                ME.controls(SCOURGE, 1),
            ]),
    ];
}
