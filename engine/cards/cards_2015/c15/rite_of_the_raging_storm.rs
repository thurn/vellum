// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of the Raging Storm {3}{R}{R}
//! Enchantment
//!
//! Creatures named Lightning Rager can't attack you or planeswalkers you control.
//! At the beginning of each player's upkeep, that player creates a 5/1 red Elemental creature token
//! named Lightning Rager. It has trample, haste, and "At the beginning of the end step, sacrifice
//! this token."
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LIGHTNING_RAGER: CardDef = Token::LightningRager
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .card();

pub static CARD: CardDef = Printed::RiteOfTheRagingStorm
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackYouOrYourPlaneswalkers(permanents(Filter::All(&[
                creature(),
                Filter::Named("Lightning Rager"),
            ]))),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&create_tokens(that_player(), &LIGHTNING_RAGER, 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&LIGHTNING_RAGER]);
