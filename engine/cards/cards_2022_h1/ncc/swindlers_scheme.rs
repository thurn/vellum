// Generated from the card store by `just card header`: notes go below the end marker.
//! Swindler's Scheme {2}{U}
//! Enchantment
//!
//! Whenever an opponent casts a spell from their hand, you may reveal the top card of your library.
//! If it shares a card type with that spell, counter that spell and that opponent may cast the
//! revealed card without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If it shares a card type with that spell".
const SHARES_A_TYPE: Condition = Condition::Compare(
    Amount::Count(&matching(
        &top_of_library(&Players::You, 1),
        Filter::SharesCardTypeWith(&Objects::TriggeredOn),
    )),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::SwindlersScheme
    .abilities(&[Ability::triggered(&Trigger::casts_from(
        Players::EachOpponent,
        Filter::Any,
        Zone::Hand,
    ))
    .effect(&sequence(&[
        may(you(), &reveal(top_of_library(&Players::You, 1))),
        if_then(
            if_you_do(),
            &if_then(
                SHARES_A_TYPE,
                &sequence(&[
                    counter(Objects::TriggeredOn),
                    may_cast_free(Players::ThatPlayer, top_of_library(&Players::You, 1)),
                ]),
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCHEME: &str = Card::SwindlersScheme;
    const BEAR: &str = Prop::GreenCreature;
    const SAMBAR: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Swindler's Scheme counters the spell and offers its caster the card")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SCHEME])
            .hand(P1, &[BEAR])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .library(P0, &[SAMBAR])
            .actions(&[
                THEM.casts(BEAR),
                Resolve,
                ME.yes(),
                THEM.chooses(DecisionKind::CastOffer, SAMBAR),
                Resolve,
                THEM.has(Zone::Graveyard, BEAR, 1),
                THEM.controls(SAMBAR, 1),
            ]),
        Scenario::new("Swindler's Scheme leaves a spell of another card type alone")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SCHEME])
            .hand(P1, &[BEAR])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .library(P0, &[Card::Forest, Card::Forest])
            .actions(&[
                THEM.casts(BEAR),
                Resolve,
                ME.yes(),
                Resolve,
                THEM.controls(BEAR, 1),
            ]),
    ];
}
