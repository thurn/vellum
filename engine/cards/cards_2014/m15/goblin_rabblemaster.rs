// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Rabblemaster {2}{R}
//! Creature — Goblin Warrior, 2/2
//!
//! Other Goblin creatures you control attack each combat if able.
//! At the beginning of combat on your turn, create a 1/1 red Goblin creature token with haste.
//! Whenever this creature attacks, it gets +1/+0 until end of turn for each other attacking Goblin.
// End of the generated card header.
// Provisional (unread efd9294dfe1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Goblin Rabblemaster
static GOBLIN: CardDef = Token::GoblinToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::GoblinRabblemaster
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Goblin),
            ])))),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .effect(&create_tokens(you(), &GOBLIN, 1)),
        whenever_attacks(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Attacking,
                ])))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&GOBLIN]);
