// Generated from the card store by `just card header`: notes go below the end marker.
//! From Under the Floorboards {3}{B}{B}
//! Sorcery
//!
//! Madness {X}{B}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
//! Create three tapped 2/2 black Zombie creature tokens and you gain 3 life. If this spell's
//! madness cost was paid, instead create X of those tokens and you gain X life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::FromUnderTheFloorboards
    .casting(&[CastingOption::Madness(mana("{X}{B}{B}"))])
    .abilities(&[
        Ability::spell().effect(&if_else(
            Condition::Paid(CastingKind::Madness),
            &sequence(&[
                create_tokens_arriving(you(), &ZOMBIE, Amount::X, Arrival::TAPPED),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::X,
                },
            ]),
            &sequence(&[
                create_tokens_arriving(you(), &ZOMBIE, Amount::Fixed(3), Arrival::TAPPED),
                gain_life(you(), 3),
            ]),
        )),
        Ability::madness(),
    ])
    .card()
    .creating(&[&ZOMBIE]);
