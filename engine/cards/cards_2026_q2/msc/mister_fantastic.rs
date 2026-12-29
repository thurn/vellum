// Generated from the card store by `just card header`: notes go below the end marker.
//! Mister Fantastic {2}{U}
//! Legendary Creature — Human Scientist Hero, 2/4
//!
//! Reach, vigilance
//! At the beginning of combat on your turn, if you've cast a noncreature spell this turn, draw a
//! card.
//! {R}{G}{W}{U}, {T}: Copy target triggered ability you control twice. You may choose new targets
//! for the copies.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MisterFantastic
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{R}{G}{W}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::TriggeredAbility,
                Filter::Whose(&Players::You),
            ))
            .effect(&copy_spell_times(target(), Amount::Fixed(2))),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();
