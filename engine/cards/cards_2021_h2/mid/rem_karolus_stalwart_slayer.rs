// Generated from the card store by `just card header`: notes go below the end marker.
//! Rem Karolus, Stalwart Slayer {1}{R}{W}
//! Legendary Creature — Human Knight, 2/3
//!
//! Flying, haste
//! If a spell would deal damage to you or another permanent you control, prevent that damage.
//! If a spell would deal damage to an opponent or a permanent an opponent controls, it deals that
//! much damage plus 1 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DamageMatch, Replaced, Rewrite};
const A_SPELL: Filter = Filter::InZone(Zone::Stack);
static TO_YOURS: DamageMatch = DamageMatch {
    source: A_SPELL,
    to: Some(Recipients::Both(
        Players::You,
        Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Whose(&Players::You),
        }),
    )),
    combat: None,
};
static TO_THEIRS: DamageMatch = DamageMatch {
    source: A_SPELL,
    to: Some(Recipients::Both(
        Players::EachOpponent,
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Whose(&Players::EachOpponent),
        },
    )),
    combat: None,
};
pub static CARD: CardDef = Printed::RemKarolusStalwartSlayer
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&TO_YOURS),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::replacing(&damage_plus(&TO_THEIRS, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REM: &str = Card::RemKarolusStalwartSlayer;
    const BURN: &str = Card::Shock;

    pub const SCENARIOS: &[Scenario] = &[
        // A spell at my creature is prevented, a spell at the opponent deals 1 more, and
        // combat damage from a permanent is unchanged.
        Scenario::new("only damage from spells is prevented or raised")
            .battlefield(P0, &[REM, Prop::Vanilla, Card::Mountain, Card::Mountain])
            .hand(P0, &[BURN, BURN])
            .interaction(&[BURN])
            .actions(&[
                ME.casts(BURN),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.casts(BURN),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(REM),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
            ]),
    ];
}
