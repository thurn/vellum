// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Refinery {4}{R}{R}
//! Artifact
//!
//! If you would get one or more {E} (energy counters), you get twice that many {E} instead.
//! {T}: You get {E}, then you may pay one or more {E}. If you do, create an X/X black Aetherborn
//! creature token, where X is the amount of {E} paid this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

static AETHERBORN: CardDef = Token::AetherbornToken
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_AETHERBORN: SizedTokens = SizedTokens {
    player: you(),
    token: &AETHERBORN,
    count: Amount::Fixed(1),
    size: Amount::Paid(PaidAmount::CountersPaid),
};

pub static CARD: CardDef = Printed::AetherRefinery
    .abilities(&[
        Ability::replacing(&Replacement::counters_got(
            Players::You,
            CounterKind::Energy,
            Rewrite::Multiply(2),
        )),
        Ability::activated(Cost::TAP).effect(&sequence(&[
            add_player_counters(you(), CounterKind::Energy, 1),
            may_pay_positive_counters(you(), CounterKind::Energy),
            if_then(if_you_do(), &Effect::CreateSizedTokens(&SIZED_AETHERBORN)),
        ])),
    ])
    .card()
    .creating(&[&AETHERBORN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
