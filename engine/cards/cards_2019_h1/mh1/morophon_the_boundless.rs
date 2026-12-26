// Generated from the card store by `just card header`: notes go below the end marker.
//! Morophon, the Boundless {7}
//! Legendary Creature — Shapeshifter, 6/6
//!
//! Changeling (This card is every creature type.)
//! As Morophon enters, choose a creature type.
//! Spells of the chosen type you cast cost {W}{U}{B}{R}{G} less to cast. This effect reduces only
//! the amount of colored mana you pay.
//! Other creatures you control of the chosen type get +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorophonTheBoundless
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Chosen(ChosenKind::CreatureType),
            SpellCost::LessColoredMana(&mana("{W}{U}{B}{R}{G}")),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Chosen(ChosenKind::CreatureType),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
