// Generated from the card store by `just card header`: notes go below the end marker.
//! Irencrag Feat {1}{R}{R}{R}
//! Sorcery
//!
//! Add seven {R}. You can cast only one more spell this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IrencragFeat
    .abilities(&[Ability::spell().effect(&sequence(&[
        add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(7)),
        Effect::ChangeRule {
            rule: &RuleChange {
                players: Players::You,
                what: Governed::MoreSpellsThisTurn(1),
                when: When::Never,
            },
            duration: Duration::EndOfTurn,
        },
    ]))])
    .card();
