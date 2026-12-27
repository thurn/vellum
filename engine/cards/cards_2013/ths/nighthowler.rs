// Generated from the card store by `just card header`: notes go below the end marker.
//! Nighthowler {1}{B}{B}
//! Enchantment Creature — Horror, 0/0
//!
//! Bestow {2}{B}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! This creature and enchanted creature each get +X/+X, where X is the number of creature cards in
//! all graveyards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of creature cards in all graveyards."
const DEAD: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::EachPlayer,
    Filter::Types(Types::CREATURE),
));

/// "This creature ... gets +X/+X."
static THIS_GROWS: LayerSpec = LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::pt_by(&DEAD, &DEAD, PtSigns::Plus)],
};

/// "Enchanted creature gets +X/+X."
static ENCHANTED_GROWS: LayerSpec = LayerSpec {
    affected: Objects::AttachedTo,
    condition: None,
    modifications: &[Modification::pt_by(&DEAD, &DEAD, PtSigns::Plus)],
};

const GROWS: &[Ability] = &[
    Ability::static_ability(&THIS_GROWS).where_x(),
    Ability::static_ability(&ENCHANTED_GROWS).where_x(),
];

const FACE: Face = Printed::Nighthowler
    .casting(&[CastingOption::bestow(mana("{2}{B}{B}"))])
    .abilities(GROWS);

pub static CARD: CardDef = card(Card::Nighthowler, &[FACE, FACE.bestowed()]);
