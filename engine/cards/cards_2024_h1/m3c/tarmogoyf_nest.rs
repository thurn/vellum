// Generated from the card store by `just card header`: notes go below the end marker.
//! Tarmogoyf Nest {2}{G}
//! Kindred Enchantment — Lhurgoyf Aura
//!
//! Enchant land
//! Enchanted land has "{1}{G}, {T}: Create a Tarmogoyf token." (It's a {1}{G} Lhurgoyf creature
//! with "Tarmogoyf's power is equal to the number of card types among cards in all graveyards and
//! its toughness is equal to that number plus 1.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARD_TYPES: Amount = Amount::CardTypesAmong(&Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::Any,
});

static GOYF: CardDef = Token::Tarmogoyf
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&CARD_TYPES, &Amount::Plus(1, &CARD_TYPES))],
    })])
    .card();

pub static CARD: CardDef = Printed::TarmogoyfNest
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &GOYF,
            1,
        )),
    ])
    .card()
    .creating(&[&GOYF]);
