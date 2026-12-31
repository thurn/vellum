// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord of the Forsaken {4}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying, trample
//! {B}, Sacrifice another creature: Target player mills three cards.
//! Pay 1 life: Add {C}. Spend this mana only to cast a spell from your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SPENT_ONLY_0: ManaRestriction = ManaRestriction {
    cast: Filter::Owned(&Players::You),
    from: ZoneSet::of(Zone::Graveyard),
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::LordOfTheForsaken
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::player())
        .effect(&mill(target_player(), 3)),
        Ability::mana(
            Cost::of_parts(&[CostPart::Life(1)]),
            ManaSet::one(ManaColor::Colorless),
        )
        .spent_only(&SPENT_ONLY_0),
    ])
    .card();
