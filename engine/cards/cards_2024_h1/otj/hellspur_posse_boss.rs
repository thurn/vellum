// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellspur Posse Boss {2}{R}{R}
//! Creature — Lizard Rogue, 2/4
//!
//! Other outlaws you control have haste. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are
//! outlaws.)
//! When this creature enters, create two 1/1 red Mercenary creature tokens with "{T}: Target
//! creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MERCENARY: CardDef = Token::MercenaryToken
    .abilities(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();

const OUTLAWS_YOU_CONTROL: Filter = Filter::All(&[Filter::OUTLAW, yours()]);

pub static CARD: CardDef = Printed::HellspurPosseBoss
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(OUTLAWS_YOU_CONTROL)),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        when_enters(&create_tokens(you(), &MERCENARY, 2)),
    ])
    .card()
    .creating(&[&MERCENARY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
