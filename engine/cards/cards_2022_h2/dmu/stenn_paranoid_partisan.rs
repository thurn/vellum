// Generated from the card store by `just card header`: notes go below the end marker.
//! Stenn, Paranoid Partisan {W}{U}
//! Legendary Creature — Human Wizard, 2/2
//!
//! As Stenn enters, choose a card type other than creature or land.
//! Spells you cast of the chosen type cost {1} less to cast.
//! {1}{W}{U}: Exile Stenn. Return it to the battlefield under its owner's control at the beginning
//! of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StennParanoidPartisan
    .abilities(&[
        Ability::replacing(&Replacement::choose_card_type_as_enters_among(
            &Filter::Not(&Filter::Types(Types::CREATURE.union(Types::LAND))),
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Chosen(ChosenKind::CardType),
            SpellCost::Less(1),
        )),
        Ability::activated(Cost::mana(mana("{1}{W}{U}")))
            .effect(&sequence(&[exile(this()), delay_with(3, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
