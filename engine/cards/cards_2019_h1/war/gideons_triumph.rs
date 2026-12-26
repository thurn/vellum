// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon's Triumph {1}{W}
//! Instant
//!
//! Target opponent sacrifices a creature of their choice that attacked or blocked this turn. If you
//! control a Gideon planeswalker, that player sacrifices two of those creatures of their choice
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT_FOUGHT: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AnyOf(&[Filter::AttackedThisTurn, Filter::BlockedThisTurn]),
]);

pub static CARD: CardDef = Printed::GideonsTriumph
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Gideon),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &sacrifice_chosen(target_player(), THAT_FOUGHT, 2),
            &sacrifice_chosen(target_player(), THAT_FOUGHT, 1),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();
