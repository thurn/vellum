// Generated from the card store by `just card header`: notes go below the end marker.
//! Nylea, God of the Hunt {3}{G}
//! Legendary Enchantment Creature — God, 6/6
//!
//! Indestructible
//! As long as your devotion to green is less than five, Nylea isn't a creature. (Each {G} in the
//! mana costs of permanents you control counts toward your devotion to green.)
//! Other creatures you control have trample.
//! {3}{G}: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread fd3b9482ce73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyleaGodOfTheHunt
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::GREEN,
                },
                Comparison::LessThan,
                Amount::Fixed(5),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::activated(Cost::mana(mana("{3}{G}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
