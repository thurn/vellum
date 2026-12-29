// Generated from the card store by `just card header`: notes go below the end marker.
//! Forger's Foundry {2}{U}
//! Artifact
//!
//! {T}: Add {U}. When you spend this mana to cast an instant or sorcery spell with mana value 3 or
//! less, you may exile that spell instead of putting it into its owner's graveyard as it resolves.
//! {3}{U}{U}, {T}: You may cast any number of spells from among cards exiled with this artifact
//! without paying their mana costs. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OFFERS_EXILE: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::OfferExileOnResolution {
        spells: Filter::All(&[instant_or_sorcery(), mana_value_at_most(3)]),
        ability: AbilityIx::new(1),
    }),
};

pub static CARD: CardDef = Printed::ForgersFoundry
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&OFFERS_EXILE),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::OnStack(
            StackEffect::MayExileLinkedAsResolves(Objects::TriggeredOn),
        )),
        Ability::activated(Cost::of(mana("{3}{U}{U}"), &[CostPart::TAP]))
            .effect(&may_cast_any_number_of_free(you(), exiled_with_this()))
            .as_a_sorcery(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
