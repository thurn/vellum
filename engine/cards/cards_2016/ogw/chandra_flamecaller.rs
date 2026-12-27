// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Flamecaller {4}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 4
//!
//! +1: Create two 3/1 red Elemental creature tokens with haste. Exile them at the beginning of the
//! next end step.
//! 0: Discard all the cards in your hand, then draw that many cards plus one.
//! −X: Chandra deals X damage to each creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Chandra, Flamecaller
static ELEMENTAL: CardDef = Token::ElementalTokenR.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::ChandraFlamecaller
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            create_tokens(you(), &ELEMENTAL, 2),
            delay_with(3, those()),
        ])),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            Effect::Draw {
                player: you(),
                count: Amount::Plus(1, &Amount::ThatMany),
            },
        ])),
        Ability::activated(Cost::loyalty_x()).effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::X,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::The(ReferenceNoun::Card))])])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
