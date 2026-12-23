// Generated from the card store by `just card header`: notes go below the end marker.
//! The Soul Stone {1}{B}
//! Legendary Artifact — Infinity Stone
//!
//! Indestructible
//! {T}: Add {B}.
//! {6}{B}, {T}, Exile a creature you control: Harness The Soul Stone. (Once harnessed, its ∞
//! ability is active.)
//! ∞ — At the beginning of your upkeep, return target creature card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheSoulStone
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(
            mana("{6}{B}"),
            &[
                CostPart::This(CostAction::Tap),
                CostPart::exile(1, Zone::Battlefield, creature_you_control()),
            ],
        ))
        .effect(&Effect::Keyword(&KeywordEffect::Harness)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))
            .effect(&return_to_battlefield(target()))
            .infinity(),
    ])
    .card();
