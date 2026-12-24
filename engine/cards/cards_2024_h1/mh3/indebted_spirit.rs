// Generated from the card store by `just card header`: notes go below the end marker.
//! Indebted Spirit {W}
//! Enchantment Creature — Spirit, 1/1
//!
//! Bestow {2}{W} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Afterlife 1 (When this permanent is put into a graveyard from the battlefield, create a 1/1
//! white and black Spirit creature token with flying.)
//! Enchanted creature gets +1/+1 and has afterlife 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritTokenWb11.keywords(Keywords::FLYING).card();
static SPIRITS: Effect = create_tokens(you(), &SPIRIT, 1);
const AFTERLIFE: Ability = Ability::afterlife(&SPIRITS);

const FACE: Face = Printed::IndebtedSpirit
    .casting(&[CastingOption::Bestow(mana("{2}{W}"))])
    .abilities(&[
        AFTERLIFE,
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
        }),
    ])
    .grants(&[AFTERLIFE]);

pub static CARD: CardDef =
    card(Card::IndebtedSpirit, &[FACE, FACE.bestowed()]).creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
