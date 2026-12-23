// Generated from the card store by `just card header`: notes go below the end marker.
//! Lupinflower Village
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add {W}. Spend this mana only to cast a creature spell.
//! {1}{W}, {T}, Sacrifice this land: Look at the top six cards of your library. You may reveal a
//! Bat, Bird, Mouse, or Rabbit card from among them and put it into your hand. Put the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_SPELLS: ManaRestriction = ManaRestriction {
    cast: creature(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::LupinflowerVillage
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)).spent_only(&CREATURE_SPELLS),
        Ability::activated(Cost::of(
            mana("{1}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&dig(
            you(),
            6,
            Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
                Filter::Subtype(Subtype::Bat),
                Filter::Subtype(Subtype::Bird),
                Filter::Subtype(Subtype::Mouse),
                Filter::Subtype(Subtype::Rabbit),
            ]))),
            LibraryOrder::Random,
        )),
    ])
    .card();
