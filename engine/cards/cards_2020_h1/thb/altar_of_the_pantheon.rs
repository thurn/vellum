// Generated from the card store by `just card header`: notes go below the end marker.
//! Altar of the Pantheon {3}
//! Artifact
//!
//! Your devotion to each color and each combination of colors is increased by one.
//! {T}: Add one mana of any color. If you control a God, a Demigod, or a legendary enchantment, you
//! gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOD_DEMIGOD_OR_LEGENDARY_ENCHANTMENT: Filter = Filter::All(&[
    Filter::Whose(&Players::You),
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::God),
        Filter::Subtype(Subtype::Demigod),
        Filter::All(&[
            Filter::Supertypes(Supertypes::LEGENDARY),
            Filter::Types(Types::ENCHANTMENT),
        ]),
    ]),
]);

static CONTROL_PANTHEON: Condition = Condition::Compare(
    Amount::Count(&permanents(GOD_DEMIGOD_OR_LEGENDARY_ENCHANTMENT)),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::AltarOfThePantheon
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraDevotion(1),
            when: When::AsUsual,
        }),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::any_color(1)),
                if_then(CONTROL_PANTHEON, &gain_life(you(), 1)),
            ]),
        ),
    ])
    .card();
