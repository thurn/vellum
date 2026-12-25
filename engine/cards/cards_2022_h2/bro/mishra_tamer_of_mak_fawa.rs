// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra, Tamer of Mak Fawa {3}{B}{R}
//! Legendary Creature — Human Artificer, 4/4
//!
//! Permanents you control have "Ward—Sacrifice a permanent."
//! Each artifact card in your graveyard has unearth {1}{B}{R}. ({1}{B}{R}: Return the card from
//! your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end
//! step or if it would leave the battlefield. Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each artifact card in your graveyard".
const YOUR_ARTIFACT_CARDS: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    yours(),
    Filter::InZone(Zone::Graveyard),
]);

pub static CARD: CardDef = Printed::MishraTamerOfMakFawa
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(yours()),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(YOUR_ARTIFACT_CARDS),
            condition: None,
            modifications: &[Modification::grant_to_cards(1)],
        }),
        Ability::unearth_exile(),
    ])
    .grants(&[
        Ability::ward(Cost::part(&CostPart::sacrifice(Filter::Any))),
        Ability::unearth(mana("{1}{B}{R}"), 2),
    ])
    .card();
