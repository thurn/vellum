// Generated from the card store by `just card header`: notes go below the end marker.
//! Rat Out {B}
//! Instant
//!
//! Up to one target creature gets -1/-1 until end of turn. You create a 1/1 black Rat creature
//! token with "This token can't block."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rat Out
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::RatOut
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &RAT, 1),
        ]))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&RAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
