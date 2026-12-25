// Generated from the card store by `just card header`: notes go below the end marker.
//! Cazur, Ruthless Stalker {3}{G}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Partner with Ukkima, Stalking Shadow (When this creature enters, target player may put Ukkima
//! into their hand from their library, then shuffle.)
//! Whenever a creature you control deals combat damage to a player, put a +1/+1 counter on that
//! creature.
// End of the generated card header.
// Provisional (unread 3c88d59e71d7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::CazurRuthlessStalker
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Ukkima, Stalking Shadow")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Ukkima, Stalking Shadow"),
        )),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&add_counters(that_card(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
