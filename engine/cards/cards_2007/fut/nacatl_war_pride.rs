// Generated from the card store by `just card header`: notes go below the end marker.
//! Nacatl War-Pride {3}{G}{G}{G}
//! Creature — Cat Warrior, 3/3
//!
//! This creature must be blocked by exactly one creature if able.
//! Whenever this creature attacks, create X tokens that are copies of it and that are tapped and
//! attacking, where X is the number of creatures defending player controls. Exile the tokens at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NacatlWarPride
    .abilities(&[
        Ability::rule_change(&blocked_by(this(), BlockedBy::ExactlyOneIfAble)),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&sequence(&[
                create_copies_arriving(
                    you(),
                    this(),
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::DefendingPlayer),
                    ]))),
                    None,
                    &Arrival::attacking(each_opponent()),
                ),
                delay_with(2, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::It),
        (2, Reference::The(ReferenceNoun::Token)),
    ])])
    .card();
