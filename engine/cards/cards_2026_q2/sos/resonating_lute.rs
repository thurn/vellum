// Generated from the card store by `just card header`: notes go below the end marker.
//! Resonating Lute {2}{U}{R}
//! Artifact
//!
//! Lands you control have "{T}: Add two mana of any one color. Spend this mana only to cast instant
//! and sorcery spells."
//! {T}: Draw a card. Activate only if you have seven or more cards in your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static INSTANTS_AND_SORCERIES: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::ResonatingLute
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&draw(you(), 1)),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(2)).spent_only(&INSTANTS_AND_SORCERIES)])
    .wordings(&[Wording::of_grant(0).says_and_spells()])
    .card();
