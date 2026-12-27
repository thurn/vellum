// Generated from the card store by `just card header`: notes go below the end marker.
//! Repel the Abominable {1}{W}
//! Instant
//!
//! Prevent all damage that would be dealt this turn by non-Human sources.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NON_HUMAN: Filter = Filter::Not(&Filter::Subtype(Subtype::Human));

pub static CARD: CardDef = Printed::RepelTheAbominable
    .abilities(&[Ability::spell().effect(&prevent_all_damage_from(
        &NON_HUMAN,
        Recipients::Both(
            each_player(),
            cards_in(Zone::Battlefield, &Players::EachPlayer, Filter::Any),
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REPEL: &str = Card::RepelTheAbominable;
    const SHOCK: &str = Card::Shock;
    const BEARS: &str = Card::GrizzlyBears;
    // A 1/1 Human Wizard: "{T}: This creature deals 1 damage to any target."
    const HUMAN: &str = Card::ProdigalSorcerer;

    const SHIELDED: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[Card::Plains, Card::Plains, Card::Mountain, HUMAN, BEARS],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[REPEL, SHOCK])
        .interaction(&[SHOCK, HUMAN]);

    pub const SCENARIOS: &[Scenario] = &[
        // An instant has no creature type, so it is a non-Human source.
        SHIELDED
            .titled("Repel the Abominable stops a spell's damage to an opponent")
            .actions(&[
                ME.casts(REPEL),
                Resolve,
                ME.casts(SHOCK),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
            ]),
        SHIELDED
            .interaction(&[])
            .battlefield(P0, &[Card::Plains, Card::Plains, BEARS])
            .hand(P0, &[REPEL])
            .titled("Repel the Abominable stops combat damage of a creature that isn't a Human")
            .actions(&[
                ME.casts(REPEL),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                THEM.chooses(DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::PostcombatMain),
                ME.controls(BEARS, 1),
                THEM.controls(BEARS, 1),
            ]),
        SHIELDED
            .titled("Repel the Abominable lets a Human's damage through")
            .actions(&[
                ME.casts(REPEL),
                Resolve,
                ME.activates(HUMAN, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(19),
            ]),
    ];
}
