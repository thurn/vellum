// Generated from the card store by `just card header`: notes go below the end marker.
//! False Dawn {1}{W}
//! Sorcery
//!
//! Until end of turn, spells and abilities you control that would add colored mana instead add that
//! much white mana. Until end of turn, you may spend white mana as though it were mana of any
//! color.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may spend white mana as though it were mana of any color", one color at a time.
const fn white_as(to: ManaColor) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::SpendColorAsColor {
            from: ManaColor::White,
            to,
        },
        when: When::AsUsual,
    }
}

pub static CARD: CardDef = Printed::FalseDawn
    .abilities(&[Ability::spell().effect(&sequence(&[
        change_mana(
            &ManaChange::ColoredBecomes(ManaColor::White),
            Duration::EndOfTurn,
        ),
        change_rule(&const { white_as(ManaColor::Blue) }, Duration::EndOfTurn),
        change_rule(&const { white_as(ManaColor::Black) }, Duration::EndOfTurn),
        change_rule(&const { white_as(ManaColor::Red) }, Duration::EndOfTurn),
        change_rule(&const { white_as(ManaColor::Green) }, Duration::EndOfTurn),
        draw(you(), 1),
    ]))])
    .card();
