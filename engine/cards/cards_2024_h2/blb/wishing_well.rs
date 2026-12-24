// Generated from the card store by `just card header`: notes go below the end marker.
//! Wishing Well {3}{U}
//! Artifact
//!
//! {T}: Put a coin counter on this artifact. When you do, you may cast target instant or sorcery
//! card with mana value equal to the number of coin counters on this artifact from your graveyard
//! without paying its mana cost. If that spell would be put into your graveyard, exile it instead.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Mana value equal to the number of coin counters on this artifact".
const COINS: Amount = Amount::Counters(Objects::This, CounterKind::Coin);

pub static CARD: CardDef = Printed::WishingWell
    .abilities(&[
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::Coin, 1),
                reflexive(Condition::Did, 1),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::Equal,
                    StatValue::Amount(&COINS),
                ),
                yours(),
            ])))
            .effect(&may_cast_on(you(), target(), &FREE_THEN_EXILED)),
    ])
    .card();

static FREE_THEN_EXILED: CastTerms = CastTerms::FREE.exiled_instead();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
