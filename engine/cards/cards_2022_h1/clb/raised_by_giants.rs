// Generated from the card store by `just card header`: notes go below the end marker.
//! Raised by Giants {5}{G}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have base power and toughness 10/10 and are Giants in addition to
//! their other types.
// End of the generated card header.

use crate::prelude::*;

/// "Commander creatures you own", whoever controls them.
static COMMANDER_CREATURE_YOU_OWN: Filter = Filter::All(&[
    Filter::Commander,
    Filter::Types(Types::CREATURE),
    Filter::Owned(&Players::You),
]);

pub static CARD: CardDef = Printed::RaisedByGiants
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(COMMANDER_CREATURE_YOU_OWN),
        condition: None,
        modifications: &[
            Modification::SetBasePt(&Amount::Fixed(10), &Amount::Fixed(10)),
            Modification::AddSubtype(Subtype::Giant),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIANTS: &str = Card::RaisedByGiants;
    const MINE: &str = Prop::Vanilla;
    const OTHER: &str = Prop::GreenCreature;
    const THEIRS: &str = Prop::Flier;

    /// A three-seat Commander game in P0's first main phase, with Raised by Giants and P0's two
    /// commanders on the battlefield, and P1's commander beside a creature that is none.
    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .commander(P0, MINE)
        .commander(P0, OTHER)
        .commander(P1, THEIRS)
        .command_zone(P2, &[THEIRS])
        .battlefield(P0, &[GIANTS, MINE, OTHER, Prop::Artifact])
        .battlefield(P1, &[THEIRS]);

    pub const SCENARIOS: &[Scenario] = &[POD
        .titled("each of two commander creatures you own is a 10/10 Giant")
        .actions(&[
            ME.pt(MINE, 10, 10),
            ME.pt(OTHER, 10, 10),
            ME.creature(GIANTS, false),
            THEM.pt(THEIRS, 3, 1),
        ])];
}
