// Generated from the card store by `just card header`: notes go below the end marker.
//! Pugnacious Pugilist {3}{R}{R}
//! Creature — Ogre Warrior, 4/4
//!
//! Whenever this creature attacks, create a tapped and attacking 1/1 red Devil creature token with
//! "When this token dies, it deals 1 damage to any target."
//! Blitz {3}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature
//! dies, draw a card." Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pugnacious Pugilist
static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef = Printed::PugnaciousPugilist
    .abilities(&[
        whenever_attacks(&create_attacking_tokens(you(), &DEVIL, 1, each_opponent())),
        Ability::blitz(),
        Ability::BLITZ_DRAW,
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Blitz {
        cost: mana("{3}{R}"),
        parts: &[],
    }])
    .card()
    .creating(&[&DEVIL]);
