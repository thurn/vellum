// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Battlewagon {5}
//! Artifact Creature — Juggernaut, 0/3
//!
//! Trample
//! This creature can't block.
//! When this creature attacks, sacrifice it at end of combat.
//! Tap an untapped creature you control: This creature gets +X/+0 until end of turn, where X is the
//! power of the creature tapped this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KeldonBattlewagon
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        whenever_attacks(&delay(3)),
        Ability::activated(Cost::of_parts(&[CostPart::tap_n(creature(), 1)])).effect(&modify(
            this(),
            &[Modification::pt_by(
                &Amount::Power(Objects::Paid(CostAction::Tap)),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
