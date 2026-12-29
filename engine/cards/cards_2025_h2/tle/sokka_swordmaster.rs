// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokka, Swordmaster {2}{W}
//! Legendary Creature — Human Warrior Ally, 3/3
//!
//! Vigilance
//! Equipment spells you cast cost {1} less to cast for each Ally you control.
//! At the beginning of combat on your turn, attach up to one target Equipment you control to Sokka.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SokkaSwordmaster
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Equipment),
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Ally),
                Filter::Whose(&Players::You),
            ])))),
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Equipment), yours()]),
            ))
            .effect(&attach(target(), this())),
    ])
    .card();
