// Generated from the card store by `just card header`: notes go below the end marker.
//! Discreet Retreat {3}{B}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Add two mana of any one color. Spend this mana only to cast outlaw
//! spells or activate abilities of outlaw sources." (Assassins, Mercenaries, Pirates, Rogues, and
//! Warlocks are outlaws.)
//! Whenever you cast your first outlaw spell each turn, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OUTLAW_MANA: ManaRestriction = ManaRestriction {
    cast: Filter::OUTLAW,
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&Filter::OUTLAW),
    rider: None,
};

pub static CARD: CardDef = Printed::DiscreetRetreat
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::OUTLAW).numbered(CastNumber::ByCasterMatching(1)),
        )
        .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(2)).spent_only(&OUTLAW_MANA)])
    .wordings(&[Wording::of(2).says_you().joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
