// Generated from the card store by `just card header`: notes go below the end marker.
//! Galazeth Prismari {2}{U}{R}
//! Legendary Creature — Elder Dragon, 3/4
//!
//! Flying
//! When Galazeth Prismari enters, create a Treasure token.
//! Artifacts you control have "{T}: Add one mana of any color. Spend this mana only to cast an
//! instant or sorcery spell."
// End of the generated card header.
// Provisional (unread 158523a3127f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
static SPENT_ONLY_0: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::GalazethPrismari
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&SPENT_ONLY_0)])
    .card()
    .creating(&[&TREASURE]);
