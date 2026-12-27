// Generated from the card store by `just card header`: notes go below the end marker.
//! Magosi, the Waterveil
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
//! {U}, {T}: Put an eon counter on this land. Skip your next turn.
//! {T}, Remove an eon counter from this land and return it to its owner's hand: Take an extra turn
//! after this one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_TURN: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipTurn(you()));

pub static CARD: CardDef = Printed::MagosiTheWaterveil
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP])).effect(&sequence(&[
            add_counters(this(), CounterKind::Eon, 1),
            Effect::Keyword(&SKIP_TURN),
        ])),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Eon),
            CostPart::RETURN_THIS,
        ]))
        .effect(&extra_turn(you())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
