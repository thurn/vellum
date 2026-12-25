// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri's Warcrafting {1}{R}{R}
//! Sorcery
//!
//! Nahiri's Warcrafting deals 5 damage to target creature, planeswalker, or battle. Look at the top
//! X cards of your library, where X is the excess damage dealt this way. You may exile one of those
//! cards. Put the rest on the bottom of your library in a random order. You may play the exiled
//! card this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MAY_EXILE_ONE: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::Any,
    to: PutTo::Exile,
    different: None,
};

pub static CARD: CardDef = Printed::NahirisWarcrafting
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE
                .union(Types::PLANESWALKER)
                .union(Types::BATTLE),
        )))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            dig_looking(
                you(),
                Amount::ExcessDamage(target()),
                Taken::Choose(&MAY_EXILE_ONE),
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ]))])
    .card();
