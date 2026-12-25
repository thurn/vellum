// Generated from the card store by `just card header`: notes go below the end marker.
//! Springleaf Parade {X}{G}{G}
//! Enchantment
//!
//! When this enchantment enters, create X 1/1 colorless Shapeshifter creature tokens with
//! changeling. (They're every creature type.)
//! Creature tokens you control have "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (unread 2f1f24395058, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Springleaf Parade
static SHAPESHIFTER: CardDef = Token::ShapeshifterToken
    .keywords(Keywords::CHANGELING)
    .card();

pub static CARD: CardDef = Printed::SpringleafParade
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &SHAPESHIFTER,
            Amount::X,
            Arrival::NONE,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card()
    .creating(&[&SHAPESHIFTER]);
