// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn's Sylex {3}
//! Legendary Artifact
//!
//! Karn's Sylex enters tapped.
//! Players can't pay life to cast spells or to activate abilities that aren't mana abilities.
//! {X}, {T}, Exile Karn's Sylex: Destroy each nonland permanent with mana value X or less. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KarnsSylex
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PayLifeToCastOrActivate,
            when: When::Never,
        }),
        Ability::activated(Cost::of(
            mana("{X}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .effect(&destroy(permanents(Filter::All(&[
            Filter::Not(&Filter::Types(Types::LAND)),
            mana_value_at_most_x(),
        ])))),
    ])
    .card();
