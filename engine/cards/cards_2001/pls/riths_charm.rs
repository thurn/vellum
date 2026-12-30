// Generated from the card store by `just card header`: notes go below the end marker.
//! Rith's Charm {R}{G}{W}
//! Instant
//!
//! Choose one —
//! • Destroy target nonbasic land.
//! • Create three 1/1 green Saproling creature tokens.
//! • Prevent all damage a source of your choice would deal this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::RithsCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(TargetKind::Permanent, nonbasic_land())],
        ),
        Mode::new(&create_tokens(you(), &SAPROLING, 3), &[]),
        Mode::new(
            &prevent_all_from_chosen_source(Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                },
            )),
            &[],
        ),
    ]))])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
