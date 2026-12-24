// Generated from the card store by `just card header`: notes go below the end marker.
//! Ayli, Eternal Pilgrim {W}{B}
//! Legendary Creature — Kor Cleric, 2/3
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! {1}, Sacrifice another creature: You gain life equal to the sacrificed creature's toughness.
//! {1}{W}{B}, Sacrifice another creature: Exile target nonland permanent. Activate only if you have
//! at least 10 life more than your starting life total.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TEN_ABOVE_STARTING: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::AtLeast,
    Amount::Plus(10, &Amount::StartingLife(Players::You)),
);

pub static CARD: CardDef = Printed::AyliEternalPilgrim
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
        }),
        Ability::activated(Cost::of(
            mana("{1}{W}{B}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .only_if(&TEN_ABOVE_STARTING)
        .target(&TargetSpec::permanent(nonland()))
        .effect(&exile(target())),
    ])
    .card();
