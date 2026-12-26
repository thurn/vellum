// Generated from the card store by `just card header`: notes go below the end marker.
//! Nylea, Keen-Eyed {3}{G}
//! Legendary Enchantment Creature — God, 5/6
//!
//! Indestructible
//! As long as your devotion to green is less than five, Nylea isn't a creature.
//! Creature spells you cast cost {1} less to cast.
//! {2}{G}: Reveal the top card of your library. If it's a creature card, put it into your hand.
//! Otherwise, you may put it into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TOP: Objects = top_of_library(&Players::You, 1);

pub static CARD: CardDef = Printed::NyleaKeenEyed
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
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::CREATURE),
            SpellCost::Less(1),
        )),
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&sequence(&[
            reveal(TOP),
            if_else(
                Condition::Is(those(), Filter::Types(Types::CREATURE)),
                &return_to_hand(those()),
                &may(you(), &put_into_graveyard(those())),
            ),
        ])),
    ])
    .card();
