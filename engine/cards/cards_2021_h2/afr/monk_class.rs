// Generated from the card store by `just card header`: notes go below the end marker.
//! Monk Class {W}{U}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! The second spell you cast each turn costs {1} less to cast.
//! {W}{U}: Level 2
//! When this Class becomes level 2, return up to one target nonland permanent to its owner's hand.
//! {1}{W}{U}: Level 3
//! At the beginning of your upkeep, exile the top card of your library. For as long as it remains
//! exiled, it has "You may cast this card from exile as long as you've cast another spell this
//! turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAST_ANOTHER_SPELL: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::MonkClass
    .abilities(&[
        Ability::rule_change(&RuleChange::nth_spell_costs(
            2,
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        )),
        Ability::level(2, Cost::mana(mana("{W}{U}"))),
        Ability::becomes_class_level::<2>()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&return_to_hand(target())),
        Ability::level(3, Cost::mana(mana("{1}{W}{U}"))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .at_class_level(3)
            .effect(&sequence(&[
                exile(top_of_library(&Players::You, 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::Indefinite,
                    CastTerms::PLAIN.only_if(&CAST_ANOTHER_SPELL),
                ),
            ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card();
