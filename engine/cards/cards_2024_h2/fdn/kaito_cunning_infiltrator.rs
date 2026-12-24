// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaito, Cunning Infiltrator {1}{U}{U}
//! Legendary Planeswalker — Kaito, loyalty 3
//!
//! Whenever a creature you control deals combat damage to a player, put a loyalty counter on Kaito.
//! +1: Up to one target creature you control can't be blocked this turn. Draw a card, then discard
//! a card.
//! −2: Create a 2/1 blue Ninja creature token.
//! −9: You get an emblem with "Whenever a player casts a spell, you create a 2/1 blue Ninja
//! creature token."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

static NINJA: CardDef = Token::NinjaToken.card();

static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(target()),
    when: When::AsUsual,
};

pub static EMBLEM: CardDef = card(
    "Kaito, Cunning Infiltrator Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachPlayer,
        Filter::Any,
    ))
    .effect(&create_tokens(you(), &NINJA, 1))])],
)
.creating(&[&NINJA]);

pub static CARD: CardDef = Printed::KaitoCunningInfiltrator
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(creature_you_control()),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&add_counters(this(), CounterKind::Loyalty, 1)),
        Ability::loyalty(1)
            .target(&TargetSpec::permanent(creature_you_control()).optional())
            .effect(&sequence(&[
                change_rule(&UNBLOCKABLE, Duration::EndOfTurn),
                draw(you(), 1),
                discard(you(), 1),
            ])),
        Ability::loyalty(-2).effect(&create_tokens(you(), &NINJA, 1)),
        Ability::loyalty(-9).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&NINJA, &EMBLEM]);
