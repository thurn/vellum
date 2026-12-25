// Generated from the card store by `just card header`: notes go below the end marker.
//! Troyan, Gutsy Explorer {1}{G}{U}
//! Legendary Creature — Vedalken Scout, 1/3
//!
//! {T}: Add {G}{U}. Spend this mana only to cast spells with mana value 5 or greater or spells with
//! {X} in their mana costs.
//! {U}, {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIG_OR_X: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[mana_value_at_least(5), Filter::ManaCostHasX]),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::TroyanGutsyExplorer
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::one(ManaColor::Green), Term::one(ManaColor::Blue)],
        )
        .spent_only(&BIG_OR_X),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
