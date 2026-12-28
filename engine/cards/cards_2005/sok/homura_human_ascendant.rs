// Generated from the card store by `just card header`: notes go below the end marker.
//! Homura, Human Ascendant {4}{R}{R}
//! Legendary Creature — Human Monk, 4/4
//!
//! Homura can't block.
//! When Homura dies, return it to the battlefield flipped.
//!
//! Homura's Essence
//! Legendary Enchantment
//!
//! Creatures you control get +2/+2 and have flying and "{R}: This creature gets +1/+0 until end of
//! turn."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HomuraHumanAscendant,
    PrintedShape::HomuraHumanAscendant,
    &[
        Printed::HomuraHumanAscendant.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::Block(Objects::This),
                when: When::Never,
            }),
            Ability::triggered(&Trigger::DIES)
                .effect(&return_flipped(Objects::TriggeredOnIn(Zone::Graveyard))),
        ]),
        Printed::HomurasEssence
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                condition: None,
                modifications: &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::Grant(GrantIx::new(0)),
                ],
            })])
            .grants(
                &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
                    this(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ))],
            ),
    ],
);
