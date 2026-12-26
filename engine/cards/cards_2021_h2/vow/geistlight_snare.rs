// Generated from the card store by `just card header`: notes go below the end marker.
//! Geistlight Snare {2}{U}
//! Instant
//!
//! This spell costs {1} less to cast if you control a Spirit. It also costs {1} less to cast if you
//! control an enchantment.
//! Counter target spell unless its controller pays {3}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ONE_LESS: RuleChange = RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::Less(1));

/// "If you control a [quality]".
const fn you_control(quality: &'static Objects) -> Condition {
    Condition::Compare(
        Amount::Count(quality),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )
}

pub static CARD: CardDef = Printed::GeistlightSnare
    .abilities(&[
        Ability::rule_change(&ONE_LESS)
            .on_the_stack()
            .only_if(&you_control(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Whose(&Players::You),
            ])))),
        Ability::rule_change(&ONE_LESS)
            .on_the_stack()
            .only_if(&you_control(&permanents(Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ])))),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&unless_its_controller_pays(&counter(target()), mana("{3}"))),
    ])
    .card();
