// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontline Rush {R}{W}
//! Instant
//!
//! Choose one —
//! • Create two 1/1 red Goblin creature tokens.
//! • Target creature gets +X/+X until end of turn, where X is the number of creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Frontline Rush
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::FrontlineRush
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&create_tokens(you(), &GOBLIN, 2), &[]),
        Mode::new(
            &modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]))),
                )],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card()
    .creating(&[&GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
