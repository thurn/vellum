// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Barb {2}{R}
//! Sorcery
//!
//! Searing Barb deals 2 damage to any target. If it's a creature, it can't block this turn.
//! Incubate 1. (Create an Incubator token with a +1/+1 counter on it and "{2}: Transform this
//! token." It transforms into a 0/0 Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SearingBarb
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(2),
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::Types(Types::CREATURE),
                ),
                &change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ),
            Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(1))),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
