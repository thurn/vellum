// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Magic {3}{U}
//! Enchantment
//!
//! Instant and sorcery spells you cast cost {1} less to cast for each time you've cast a commander
//! from the command zone this game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FontOfMagic
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        SpellCost::LessBy(&Amount::CommanderCasts(Players::You)),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FONT: &str = Card::FontOfMagic;
    const DIVINATION: &str = Card::Divination;
    const DUKE: &str = Card::DukeUlderRavengard;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Two commander casts pay all of Divination's generic cost")
                .interaction(&[DIVINATION, DUKE])
                .format(GameFormat::Commander)
                .command_zone(P0, &[DUKE])
                .command_zone(P1, &[DUKE])
                .commander_casts(P0, 2)
                .battlefield(P0, &[FONT, Card::Island])
                .hand(P0, &[DIVINATION])
                .library(P0, &[Card::Island; 3])
                .actions(&[ME.casts(DIVINATION), Resolve, ME.has_cards(Zone::Hand, 2)]),
        ];
}
