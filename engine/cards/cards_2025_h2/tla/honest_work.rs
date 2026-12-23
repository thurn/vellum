// Generated from the card store by `just card header`: notes go below the end marker.
//! Honest Work {U}
//! Enchantment — Aura
//!
//! Enchant creature an opponent controls
//! When this Aura enters, tap enchanted creature and remove all counters from it.
//! Enchanted creature loses all abilities and is a Citizen with base power and toughness 1/1 and
//! "{T}: Add {C}" named Humble Merchant. (It loses all other creature types and names.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMBLE_MERCHANT: LayerSpec = LayerSpec {
    affected: Objects::AttachedTo,
    condition: None,
    modifications: &[
        Modification::LoseAllAbilities,
        Modification::SetSubtype(Subtype::Citizen),
        Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
        Modification::grant(0),
        Modification::SetName("Humble Merchant"),
    ],
};

pub static CARD: CardDef = Printed::HonestWork
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        when_enters(&sequence(&[
            Effect::Tap(Objects::AttachedTo),
            remove_all_counters(Objects::AttachedTo),
        ])),
        Ability::static_ability(&HUMBLE_MERCHANT),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();
