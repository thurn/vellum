// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline of the Guildpact {G/W}{G/U}{B/G}{R/G}
//! Enchantment
//!
//! If this card is in your opening hand, you may begin the game with it on the battlefield.
//! Each nonland permanent you control is all colors.
//! Lands you control are every basic land type in addition to their other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEGIN_ON_BATTLEFIELD: PutOnto = PutOnto {
    objects: Objects::This,
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::LeylineOfTheGuildpact
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &put_onto_battlefield(&BEGIN_ON_BATTLEFIELD),
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[nonland(), yours()])),
            condition: None,
            modifications: &[Modification::SetColors(Colors::ALL)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Types(Types::LAND), yours()])),
            condition: None,
            modifications: &[Modification::AddEveryBasicLandType],
        }),
    ])
    .card();
