// Generated from the card store by `just card header`: notes go below the end marker.
//! Phenax, God of Deception {3}{U}{B}
//! Legendary Enchantment Creature — God, 4/7
//!
//! Indestructible
//! As long as your devotion to blue and black is less than seven, Phenax isn't a creature.
//! Creatures you control have "{T}: Target player mills X cards, where X is this creature's
//! toughness."
// End of the generated card header.
// Provisional (unread 45a9a061293b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhenaxGodOfDeception
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::BLUE.union(Colors::BLACK),
                },
                Comparison::LessThan,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        })
        .where_x(),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&Effect::Mill {
            player: target_player(),
            count: Amount::Toughness(Objects::This),
        })])
    .card();
