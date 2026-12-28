// Generated from the card store by `just card header`: notes go below the end marker.
//! Cmdr. Troi, Outgoing Empath {2}{U}{R}
//! Legendary Creature — Betazoid Human Advisor, 3/3
//!
//! Vigilance
//! {T}: Target opponent whose turn it is may cast a spell from their hand without paying its mana
//! cost. If they do, you copy that spell. You may choose new targets for the copy. If they don't,
//! you draw a card.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CmdrTroiOutgoingEmpath
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Player,
            Filter::ACTIVE_OPPONENT,
        ))
        .effect(&sequence(&[
            may_cast_free(target_player(), hand_of(&target_player())),
            if_else(if_you_do(), &copy_spell(those()), &draw(you(), 1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TROI: &str = Card::CmdrTroiOutgoingEmpath;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("There is no opponent to target on your own turn")
            .battlefield(P0, &[TROI])
            .hand(P0, &[Card::Island])
            .actions(&[ME.can_activate(TROI, false)]),
        Scenario::new("The active opponent has no spell to cast so you draw")
            .seats(3)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[TROI])
            .library(P0, &[Card::Mountain])
            .actions(&[ME.activates(TROI, 0), ME.has(Zone::Hand, Card::Mountain, 1)]),
    ];
}
