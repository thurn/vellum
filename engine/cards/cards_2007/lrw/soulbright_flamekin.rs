// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulbright Flamekin {1}{R}
//! Creature — Elemental Shaman, 2/1
//!
//! {2}: Target creature gains trample until end of turn. If this is the third time this ability has
//! resolved this turn, you may add {R}{R}{R}{R}{R}{R}{R}{R}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulbrightFlamekin
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(3),
                ),
                &may(
                    you(),
                    &add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(8)),
                ),
            ),
        ]))])
    .card();
