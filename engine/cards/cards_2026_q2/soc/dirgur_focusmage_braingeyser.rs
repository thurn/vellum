// Generated from the card store by `just card header`: notes go below the end marker.
//! Dirgur Focusmage {2}{U}
//! Creature — Djinn Monk, 1/4
//!
//! Instant and sorcery spells you cast cost {1} less to cast.
//! Whenever you cast an instant or sorcery spell with mana value 5 or greater from your hand, this
//! creature becomes prepared.
//!
//! Braingeyser {X}{U}{U}
//! Sorcery
//!
//! Target player draws X cards.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPELL_MV5_FROM_HAND: Filter = Filter::All(&[
    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
    mana_value_at_least(5),
    Filter::CastFrom(Zone::Hand),
]);

pub static CARD: CardDef = card_with_shape(
    Card::DirgurFocusmageBraingeyser,
    PrintedShape::DirgurFocusmage,
    &[
        Printed::DirgurFocusmage.abilities(&[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                SpellCost::Less(1),
            )),
            Ability::triggered(&const { Trigger::casts(Players::You, SPELL_MV5_FROM_HAND) })
                .effect(&Effect::SetPrepared {
                    objects: this(),
                    prepared: true,
                }),
        ]),
        Printed::Braingeyser.abilities(&[Ability::spell().target(&TargetSpec::player()).effect(
            &Effect::Draw {
                player: target_player(),
                count: x(),
            },
        )]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
