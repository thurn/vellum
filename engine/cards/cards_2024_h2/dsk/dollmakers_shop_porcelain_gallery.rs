// Generated from the card store by `just card header`: notes go below the end marker.
//! Dollmaker's Shop {1}{W}
//! Enchantment — Room
//!
//! Whenever one or more non-Toy creatures you control attack a player, create a 1/1 white Toy
//! artifact creature token.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Porcelain Gallery {4}{W}{W}
//! Enchantment — Room
//!
//! Creatures you control have base power and toughness each equal to the number of creatures you
//! control.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TOY: CardDef = Token::ToyToken.card();

static CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[creature(), yours()])));

pub static CARD: CardDef = room(&doors(
    Card::DollmakersShopPorcelainGallery,
    &halves(
        Printed::DollmakersShop.abilities(&[Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::All(&[creature(), Filter::Not(&Filter::Subtype(Subtype::Toy))]),
            Declared::ANY.at_player(),
        ))
        .effect(&create_tokens(you(), &TOY, 1))]),
        Printed::PorcelainGallery.abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[creature(), yours()])),
            condition: None,
            modifications: &[Modification::SetBasePt(&CREATURES, &CREATURES)],
        })]),
    ),
))
.creating(&[&TOY]);
