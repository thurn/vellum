// Generated from the card store by `just card header`: notes go below the end marker.
//! Director Nick Fury {U}{R}{W}
//! Legendary Creature — Human Spy Hero, 2/4
//!
//! Hero spells you cast cost {1} less to cast.
//! Whenever you attack, look at the top four cards of your library. You may reveal a Hero card from
//! among them and put that card into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (unread f8ee7de1c94a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DirectorNickFury
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Hero),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&dig(
            you(),
            4,
            Taken::Choose(&may_reveal_into_hand(Filter::Subtype(Subtype::Hero))),
            LibraryOrder::Random,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
