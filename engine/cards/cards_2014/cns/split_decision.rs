// Generated from the card store by `just card header`: notes go below the end marker.
//! Split Decision {1}{U}
//! Instant
//!
//! Will of the council — Choose target instant or sorcery spell. Starting with you, each player
//! votes for denial or duplication. If denial gets more votes, counter the spell. If duplication
//! gets more votes or the vote is tied, copy the spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DENIAL: Amount = Amount::Votes(0);
const DUPLICATION: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::SplitDecision
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&Effect::vote(
            &["denial", "duplication"],
            &if_else(
                Condition::Compare(DENIAL, Comparison::MoreThan, DUPLICATION),
                &counter(target()),
                &copy_spell(target()),
            ),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DECISION: &str = Card::SplitDecision;
    const BOLT: &str = Card::LightningBolt;
    /// The place of each word among those the card lists.
    const DENIAL: u8 = 0;
    const DUPLICATION: u8 = 1;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two denial votes counter the targeted spell")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain, Card::Island, Card::Island])
            .hand(P0, &[BOLT, DECISION])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.casts(DECISION),
                Resolve,
                ME.chooses_number(DENIAL),
                THEM.chooses_number(DENIAL),
                THEM.life(20),
                ME.has(Zone::Graveyard, BOLT, 1),
            ]),
        Scenario::new("A tied vote copies the targeted spell")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain, Card::Island, Card::Island])
            .hand(P0, &[BOLT, DECISION])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.casts(DECISION),
                Resolve,
                ME.chooses_number(DENIAL),
                THEM.chooses_number(DUPLICATION),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(14),
            ]),
    ];
}
