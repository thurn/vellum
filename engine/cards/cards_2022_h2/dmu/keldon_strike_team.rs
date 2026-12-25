// Generated from the card store by `just card header`: notes go below the end marker.
//! Keldon Strike Team {2}{R}
//! Creature — Human Warrior, 3/1
//!
//! Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
//! When this creature enters, if it was kicked, create two 1/1 white Soldier creature tokens.
//! As long as this creature entered this turn, creatures you control have haste.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Keldon Strike Team
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::KeldonStrikeTeam
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&create_tokens(you(), &SOLDIER, 2)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::EnteredThisTurn(this())),
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&SOLDIER]);
