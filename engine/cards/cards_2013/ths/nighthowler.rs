// Generated from the card store by `just card header`: notes go below the end marker.
//! Nighthowler {1}{B}{B}
//! Enchantment Creature — Horror, 0/0
//!
//! Bestow {2}{B}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! This creature and enchanted creature each get +X/+X, where X is the number of creature cards in
//! all graveyards.
// End of the generated card header.

use crate::prelude::*;

/// "The number of creature cards in all graveyards."
const DEAD: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::EachPlayer,
    Filter::Types(Types::CREATURE),
));

/// "This creature and enchanted creature each get +X/+X", one ability for each of the two.
const fn grows(affected: Objects) -> Ability {
    Ability::static_ability(&LayerSpec {
        affected,
        condition: None,
        modifications: &[Modification::pt_by(&DEAD, &DEAD, PtSigns::Plus)],
    })
    .where_x()
}

const FACE: Face = Printed::Nighthowler
    .casting(&[CastingOption::bestow(mana("{2}{B}{B}"))])
    .abilities(&[grows(Objects::This), grows(Objects::AttachedTo)]);

pub static CARD: CardDef = card(Card::Nighthowler, &[FACE, FACE.bestowed()]);
