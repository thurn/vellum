// Generated from the card store by `just card header`: notes go below the end marker.
//! Chief Jim Hopper {2}{R}{W}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Menace
//! Whenever Chief Jim Hopper attacks, investigate once for each nontoken attacking creature. (To
//! investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this artifact: Draw a
//! card.")
//! Friends forever (You can have two commanders if both have friends forever.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate_times};

static NONTOKEN_ATTACKERS: Amount = Amount::Count(&permanents(Filter::All(&[
    creature(),
    nontoken(),
    Filter::Attacking,
])));

static INVESTIGATE: KeywordEffect = investigate_times(&NONTOKEN_ATTACKERS);

pub static CARD: CardDef = Printed::ChiefJimHopper
    .keywords(Keywords::MENACE)
    .abilities(&[
        whenever_attacks(&Effect::Keyword(&INVESTIGATE)),
        Ability::commander_keyword(CommanderKeyword::FriendsForever),
    ])
    .card()
    .creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    use crate::tokens::CLUE_TOKEN;

    const HOPPER: &str = Card::ChiefJimHopper;
    const AT_THEM: Action = ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 });
    const AT_THIRD: Action = ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 });

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "counts the nontoken creatures still attacking any player as the trigger resolves",
    )
    .seats(3)
    .interaction(&[Card::MyrMatrix])
    .battlefield(
        P0,
        &[HOPPER, Prop::Vanilla, Prop::GreenCreature, Card::MyrMatrix],
    )
    .permanents(P0, &[Permanent::token("Myr Token")])
    .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
    .hand(P1, &[Prop::Removal])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        THEM.passes(),
        ME.attacks_with(HOPPER),
        AT_THEM,
        ME.attacks_with(Prop::Vanilla),
        AT_THIRD,
        ME.attacks_with(Prop::GreenCreature),
        AT_THIRD,
        ME.attacks_with("Myr Token"),
        AT_THEM,
        THEM.casts(Prop::Removal),
        THEM.targets(Prop::Vanilla),
        Resolve,
        ME.controls(CLUE_TOKEN, 2),
    ])];
}
