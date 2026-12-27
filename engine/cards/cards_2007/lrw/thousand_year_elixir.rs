// Generated from the card store by `just card header`: notes go below the end marker.
//! Thousand-Year Elixir {3}
//! Artifact
//!
//! You may activate abilities of creatures you control as though those creatures had haste.
//! {1}, {T}: Untap target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AS_THOUGH_HASTY: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: Objects::All {
            zone: Zone::Battlefield,
            filter: creature_you_control(),
        },
        rule: PermanentRule::ActivateAsThoughHasty,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::ThousandYearElixir
    .abilities(&[
        Ability::rule_change(&AS_THOUGH_HASTY),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Untap(target())),
    ])
    .card();
