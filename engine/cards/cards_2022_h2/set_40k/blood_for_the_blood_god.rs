// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood for the Blood God! {8}{B}{B}{R}
//! Instant
//!
//! This spell costs {1} less to cast for each creature that died this turn.
//! Discard your hand, then draw eight cards. Blood for the Blood God! deals 8 damage to each
//! opponent. Exile Blood for the Blood God!
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodForTheBloodGod
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Tally(
                Players::EachPlayer,
                Tally::CreaturesDied,
                Span::ThisTurn,
            )),
        ))
        .on_the_stack(),
        Ability::spell().effect(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            draw(you(), 8),
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(8),
            },
            exile(this()),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Then, Join::Stop, Join::Stop])
        .refers(&[(1, Reference::Name)])])
    .card();
