// Generated from the card store by `just card header`: notes go below the end marker.
//! Flash Photography {2}{U}{U}
//! Sorcery
//!
//! You may cast this spell as though it had flash if it targets a permanent you control.
//! Create a token that's a copy of target permanent.
//! Flashback {4}{U}{U}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If it targets a permanent you control".
static TARGETS_YOURS: Condition = Condition::Is(
    this(),
    Filter::Targets {
        what: &Recipients::Permanents(permanents(yours())),
        only: false,
    },
);

pub static CARD: CardDef = Printed::FlashPhotography
    .flash_if(&TARGETS_YOURS)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&create_copy(you(), target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{U}{U}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PHOTO: &str = Card::FlashPhotography;
    const MINE: &str = Prop::Vanilla;
    const THEIRS: &str = Prop::Flier;

    pub const SCENARIOS: &[Scenario] = &[
        // On another player's turn only a permanent the caster controls gives the spell flash (CR
        // 601.3b), so their creature is not offered: only the Island and the caster's creature.
        Scenario::new("Flash Photography cast on their turn targets only its caster's permanents")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island, MINE],
            )
            .battlefield(P1, &[THEIRS])
            .hand(P0, &[PHOTO])
            .actions(&[
                ME.casts(PHOTO),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(MINE),
                ME.controls(MINE, 2),
                ME.has(Zone::Graveyard, PHOTO, 1),
            ]),
        // In its caster's main phase the spell needs no flash, so it copies any permanent.
        Scenario::new("Flash Photography cast in its caster's main phase copies their creature")
            .battlefield(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .battlefield(P1, &[THEIRS])
            .hand(P0, &[PHOTO])
            .actions(&[
                ME.casts(PHOTO),
                ME.targets(THEIRS),
                Resolve,
                ME.controls(THEIRS, 1),
                THEM.controls(THEIRS, 1),
            ]),
        // The permission is about the spell, so it holds for a cast with flashback too.
        Scenario::new("Flash Photography has flash for its flashback cost")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    MINE,
                ],
            )
            .battlefield(P1, &[THEIRS])
            .graveyard(P0, &[PHOTO])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: PHOTO,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(MINE),
                ME.controls(MINE, 2),
                ME.has(Zone::Exile, PHOTO, 1),
            ]),
    ];
}
