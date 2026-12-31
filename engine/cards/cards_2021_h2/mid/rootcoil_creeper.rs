// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootcoil Creeper {G}{U}
//! Creature — Plant Horror, 2/2
//!
//! {T}: Add one mana of any color.
//! {T}: Add two mana of any one color. Spend this mana only to cast spells from your graveyard.
//! {G}{U}, {T}, Exile this creature: Return target card with flashback you own from exile to your
//! hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SPENT_ONLY_0: ManaRestriction = ManaRestriction {
    cast: Filter::Owned(&Players::You),
    from: ZoneSet::of(Zone::Graveyard),
    also: AlsoPays::Nothing,
    rider: None,
};
pub static CARD: CardDef = Printed::RootcoilCreeper
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::tap_for_mana(ManaSet::any_color(2)).spent_only(&SPENT_ONLY_0),
        Ability::activated(Cost::of(mana("{G}{U}"), &[CostPart::TAP, CostPart::EXILE]))
            .target(&TargetSpec::one(
                TargetKind::ExiledCard,
                Filter::All(&[Filter::HasFlashback, Filter::Owned(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
