// Generated from the card store by `just card header`: notes go below the end marker.
//! Mischievous Catgeist {1}{U}
//! Creature — Cat Spirit, 1/1
//!
//! Whenever this creature deals combat damage to a player, draw a card.
//! Disturb {2}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Catlike Curiosity
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever this creature deals combat damage to a player, draw a card."
//! If Catlike Curiosity would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MischievousCatgeist,
    PrintedShape::MischievousCatgeist,
    &[
        Printed::MischievousCatgeist
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&draw(you(), 1)),
            ])
            .casting(&[CastingOption::Disturb(mana("{2}{U}"))]),
        Printed::CatlikeCuriosity
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::grant(0)],
                }),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Catlike Curiosity"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{2}{U}"))])
            .grants(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&draw(you(), 1)),
            ]),
    ],
);
