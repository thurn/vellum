// Generated from the card store by `just card header`: notes go below the end marker.
//! Lizard, Connors's Curse {2}{G}{G}
//! Legendary Creature — Lizard Villain, 5/5
//!
//! Trample
//! Lizard Formula — When Lizard, Connors's Curse enters, up to one other target creature loses all
//! abilities and becomes a green Lizard creature with base power and toughness 4/4.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LizardConnorssCurse
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()).other())
        .effect(&modify(
            target(),
            &[
                Modification::LoseAllAbilities,
                Modification::SetColors(Colors::GREEN),
                Modification::SetTypes(Types::CREATURE),
                Modification::SetSubtype(Subtype::Lizard),
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            ],
            Duration::Indefinite,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Lizard Formula")])
    .card();
