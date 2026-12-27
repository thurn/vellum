// Generated from the card store by `just card header`: notes go below the end marker.
//! Cryptolith Fragment {3}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add one mana of any color. Each player loses 1 life.
//! At the beginning of your upkeep, if each player has 10 or less life, transform this artifact.
//!
//! Aurora of Emrakul
//! Creature — Eldrazi Reflection, 1/4
//!
//! Flying, deathtouch
//! Whenever this creature attacks, each opponent loses 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each player has 10 or less life": the greatest life total among all players is that low.
const EACH_AT_TEN_OR_LESS: Condition = Condition::Compare(
    Amount::Most(Players::EachPlayer, &Amount::Life(Players::You)),
    Comparison::AtMost,
    Amount::Fixed(10),
);

pub static CARD: CardDef = card_with_shape(
    Card::CryptolithFragment,
    PrintedShape::CryptolithFragment,
    &[
        Printed::CryptolithFragment.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::mana_then(
                Cost::TAP,
                &sequence(&[
                    add_mana(you(), ManaSet::any_color(1)),
                    lose_life(each_player(), 1),
                ]),
            ),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .only_if(&EACH_AT_TEN_OR_LESS)
                .effect(&transform(this())),
        ]),
        Printed::AuroraOfEmrakul
            .keywords(Keywords::FLYING.union(Keywords::DEATHTOUCH))
            .abilities(&[
                Ability::triggered(&Trigger::ATTACKS).effect(&lose_life(each_opponent(), 3))
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
