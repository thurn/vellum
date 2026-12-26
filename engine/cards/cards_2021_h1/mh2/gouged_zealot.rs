// Generated from the card store by `just card header`: notes go below the end marker.
//! Gouged Zealot {3}{R}
//! Creature — Cyclops Berserker, 4/3
//!
//! Reach
//! Delirium — Whenever this creature attacks, if there are four or more card types among cards in
//! your graveyard, this creature deals 1 damage to each creature defending player controls.
// End of the generated card header.
// Provisional (unread 56106341b2eb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GougedZealot
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::DefendingPlayer),
            ]))),
            amount: Amount::Fixed(1),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
