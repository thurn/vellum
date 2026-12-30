// Generated from the card store by `just card header`: notes go below the end marker.
//! Profane Transfusion {6}{B}{B}{B}
//! Sorcery
//!
//! Two target players exchange life totals. You create an X/X colorless Horror artifact creature
//! token, where X is the difference between those players' life totals.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HORROR: CardDef = Token::HorrorToken
    .abilities(&[Ability::sized_by_x()])
    .card();

pub static CARD: CardDef = Printed::ProfaneTransfusion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(2, TargetKind::Player, Filter::Any))
        .effect(&sequence(&[
            Effect::ExchangeLifeBetween(target_player()),
            Effect::CreateSizedTokens(&SizedTokens {
                player: Players::You,
                token: &HORROR,
                count: Amount::Fixed(1),
                size: Amount::Difference(
                    &Amount::Most(target_player(), &Amount::Life(Players::You)),
                    &Amount::Fewest(target_player(), &Amount::Life(Players::You)),
                ),
            }),
        ]))])
    .card()
    .creating(&[&HORROR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
