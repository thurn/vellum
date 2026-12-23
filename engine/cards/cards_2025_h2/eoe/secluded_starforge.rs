// Generated from the card store by `just card header`: notes go below the end marker.
//! Secluded Starforge
//! Land
//!
//! {T}: Add {C}.
//! {2}, {T}, Tap X untapped artifacts you control: Target creature gets +X/+0 until end of turn.
//! Activate only as a sorcery.
//! {5}, {T}: Create a 2/2 colorless Robot artifact creature token.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Secluded Starforge
static ROBOT: CardDef = Token::RobotTokenC22.card();

pub static CARD: CardDef = Printed::SecludedStarforge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::tap_x(Filter::Types(Types::ARTIFACT)),
            ],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(&Amount::X, &Amount::Fixed(0))],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &ROBOT,
            1,
        )),
    ])
    .card()
    .creating(&[&ROBOT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
