// Generated from the card store by `just card header`: notes go below the end marker.
//! Ajani, Adversary of Tyrants {2}{W}{W}
//! Legendary Planeswalker — Ajani, loyalty 4
//!
//! +1: Put a +1/+1 counter on each of up to two target creatures.
//! −2: Return target creature card with mana value 2 or less from your graveyard to the
//! battlefield.
//! −7: You get an emblem with "At the beginning of your end step, create three 1/1 white Cat
//! creature tokens with lifelink."
// End of the generated card header.
// Provisional (unread 7aa70fceb919, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ajani, Adversary of Tyrants
static CAT: CardDef = Token::CatToken.keywords(Keywords::LIFELINK).card();
pub static EMBLEM: CardDef =
    card(
        "Ajani, Adversary of Tyrants Emblem",
        &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .effect(&create_tokens(you(), &CAT, 3))])],
    )
    .creating(&[&CAT]);

pub static CARD: CardDef = Printed::AjaniAdversaryOfTyrants
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(2),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);
