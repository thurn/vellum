// Generated from the card store by `just card header`: notes go below the end marker.
//! Antiquities on the Loose {1}{W}{W}
//! Sorcery
//!
//! Create two 2/2 red and white Spirit creature tokens. Then if this spell was cast from anywhere
//! other than your hand, put a +1/+1 counter on each Spirit you control.
//! Flashback {4}{W}{W} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Antiquities on the Loose
static SPIRIT: CardDef = Token::SpiritTokenWr22.card();

/// A copy was never cast. A cast from another player's hand or from outside the game is one
/// from anywhere other than your hand too.
const CAST_FROM_ELSEWHERE: Condition = Condition::All(&[
    Condition::Cast(Objects::This),
    Condition::Not(&Condition::CastFrom(Objects::This, Zone::Hand)),
]);

pub static CARD: CardDef = Printed::AntiquitiesOnTheLoose
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &SPIRIT, 2),
        if_then(
            CAST_FROM_ELSEWHERE,
            &add_counters(
                permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Spirit),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{W}{W}"),
        parts: &[],
    }])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANTIQUITIES: &str = Card::AntiquitiesOnTheLoose;
    const REVERBERATE: &str = Card::Reverberate;
    const SPIRIT: &str = "Spirit Token";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a copy was never cast, so only the flashed-back spell puts counters on the Spirits",
    )
    .interaction(&[REVERBERATE])
    .battlefield(
        P0,
        &[
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
        ],
    )
    .graveyard(P0, &[ANTIQUITIES])
    .hand(P0, &[REVERBERATE])
    .actions(&[
        Action::Cast {
            player: P0,
            card: ANTIQUITIES,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        ME.casts(REVERBERATE),
        Resolve,
        Resolve,
        ME.controls(SPIRIT, 2),
        ME.counters(SPIRIT, CounterKind::PlusOne, 0),
        Resolve,
        ME.controls(SPIRIT, 4),
        ME.counters(SPIRIT, CounterKind::PlusOne, 1),
    ])];
}
