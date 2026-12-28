// Generated from the card store by `just card header`: notes go below the end marker.
//! Glissa Sunseeker {2}{G}{G}
//! Legendary Creature — Elf Warrior, 3/2
//!
//! First strike
//! {T}: Destroy target artifact if its mana value is equal to the amount of unspent mana you have.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlissaSunseeker
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&if_then(
            Condition::Is(
                target(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::Equal,
                    StatValue::Amount(&Amount::UnspentMana(Players::You)),
                ),
            ),
            &destroy(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
