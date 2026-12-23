// Generated from the card store by `just card header`: notes go below the end marker.
//! Kheru Goldkeeper {1}{B}{G}{U}
//! Creature — Dragon, 3/3
//!
//! Flying
//! Whenever one or more cards leave your graveyard during your turn, create a Treasure token. (It's
//! an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
//! Renew — {2}{B}{G}{U}, Exile this card from your graveyard: Put two +1/+1 counters and a flying
//! counter on target creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::KheruGoldkeeper
    .keywords(Keywords::FLYING)
    .flavor_words(&[FlavorWord::new(1, "Renew")])
    .abilities(&[
        Ability::triggered(&Trigger::leaves_graveyard(Players::You, Filter::Any).batched())
            .triggers_while(&Condition::TurnOf(Players::You))
            .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::of(
            mana("{2}{B}{G}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            add_counters(target(), CounterKind::Flying, 1),
        ])),
    ])
    .card()
    .creating(&[&TREASURE]);
