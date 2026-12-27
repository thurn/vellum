// Generated from the card store by `just card header`: notes go below the end marker.
//! Mul Daya Channelers {1}{G}{G}
//! Creature — Elf Druid Shaman, 2/2
//!
//! Play with the top card of your library revealed.
//! As long as the top card of your library is a creature card, this creature gets +3/+3.
//! As long as the top card of your library is a land card, this creature has "{T}: Add two mana of
//! any one color."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP: Objects = Objects::LibraryTop {
    players: &Players::You,
    count: &Amount::Fixed(1),
};
pub static CARD: CardDef = Printed::MulDayaChannelers
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::CardIs(TOP, Filter::Types(Types::CREATURE))),
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::CardIs(TOP, Filter::Types(Types::LAND))),
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
