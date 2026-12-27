// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromancer's Covenant {3}{W}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, exile all creature cards from target player's graveyard, then
//! create a 2/2 black Zombie creature token for each card exiled this way.
//! Zombies you control have lifelink.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Necromancer's Covenant
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::NecromancersCovenant
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                exile(cards_in(
                    Zone::Graveyard,
                    &target_player(),
                    Filter::Types(Types::CREATURE),
                )),
                create_tokens_arriving(you(), &ZOMBIE, Amount::ThatMany, Arrival::NONE),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&ZOMBIE]);
