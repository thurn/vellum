// Generated from the card store by `just card header`: notes go below the end marker.
//! At Knifepoint {1}{B}{R}
//! Enchantment
//!
//! During your turn, outlaws you control have first strike. (Assassins, Mercenaries, Pirates,
//! Rogues, and Warlocks are outlaws.)
//! Whenever you commit a crime, create a 1/1 red Mercenary creature token with "{T}: Target
//! creature you control gets +1/+0 until end of turn. Activate only as a sorcery." This ability
//! triggers only once each turn.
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

pub static CARD: CardDef = Printed::AtKnifepoint
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(OUTLAWS_YOU_CONTROL),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
            .effect(&create_tokens(you(), &MERCENARY, 1))
            .triggers_once_each_turn(),
    ])
    .card()
    .creating(&[&MERCENARY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
