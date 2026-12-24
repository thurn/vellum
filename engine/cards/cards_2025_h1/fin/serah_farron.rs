// Generated from the card store by `just card header`: notes go below the end marker.
//! Serah Farron {1}{G}{W}
//! Legendary Creature — Human Citizen, 2/2
//!
//! The first legendary creature spell you cast each turn costs {2} less to cast.
//! At the beginning of combat on your turn, if you control two or more other legendary creatures,
//! you may transform Serah Farron.
//!
//! Crystallized Serah
//! Legendary Artifact
//!
//! The first legendary creature spell you cast each turn costs {2} less to cast.
//! Legendary creatures you control get +2/+2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY_CREATURE: Filter =
    Filter::All(&[Filter::Supertypes(Supertypes::LEGENDARY), creature()]);

/// "The first legendary creature spell you cast each turn costs {2} less to cast."
static FIRST_LEGEND: RuleChange =
    RuleChange::nth_spell_costs(1, Players::You, LEGENDARY_CREATURE, SpellCost::Less(2));

const LEGENDARY_CREATURES_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Supertypes(Supertypes::LEGENDARY),
    creature(),
    yours(),
]));

pub static CARD: CardDef = card_with_shape(
    Card::SerahFarron,
    PrintedShape::SerahFarron,
    &[
        Printed::SerahFarron.abilities(&[
            Ability::rule_change(&FIRST_LEGEND),
            Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Count(&Objects::Other(&LEGENDARY_CREATURES_YOU_CONTROL)),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                ))
                .effect(&may(you(), &transform(this()))),
        ]),
        Printed::CrystallizedSerah.abilities(&[
            Ability::rule_change(&FIRST_LEGEND),
            Ability::static_ability(&LayerSpec {
                affected: LEGENDARY_CREATURES_YOU_CONTROL,
                condition: None,
                modifications: &[Modification::ModifyPt(2, 2)],
            }),
        ]),
    ],
);
