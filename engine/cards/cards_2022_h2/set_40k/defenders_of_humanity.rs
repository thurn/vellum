// Generated from the card store by `just card header`: notes go below the end marker.
//! Defenders of Humanity {X}{2}{W}
//! Enchantment
//!
//! When this enchantment enters, create X 2/2 white Astartes Warrior creature tokens with
//! vigilance.
//! {X}{2}{W}, Exile this enchantment: Create X 2/2 white Astartes Warrior creature tokens with
//! vigilance. Activate only if you control no creatures and only during your turn.
// End of the generated card header.
// Provisional (unread 7876177dbc26, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Defenders of Humanity
static ASTARTES_WARRIOR: CardDef = Token::AstartesWarriorTokenW
    .keywords(Keywords::VIGILANCE)
    .card();

pub static CARD: CardDef = Printed::DefendersOfHumanity
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &ASTARTES_WARRIOR,
            Amount::X,
            Arrival::NONE,
        )),
        Ability::activated(Cost::of(
            mana("{X}{2}{W}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .during_your_turn()
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        ))
        .effect(&create_tokens_arriving(
            you(),
            &ASTARTES_WARRIOR,
            Amount::X,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&ASTARTES_WARRIOR]);
