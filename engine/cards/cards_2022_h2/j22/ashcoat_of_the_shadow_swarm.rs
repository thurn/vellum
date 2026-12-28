// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashcoat of the Shadow Swarm {3}{B}
//! Legendary Creature — Rat Warlock, 3/4
//!
//! Whenever Ashcoat attacks or blocks, other Rats you control get +X/+X until end of turn, where X
//! is the number of Rats you control.
//! At the beginning of your end step, you may mill four cards. If you do, return up to two Rat
//! creature cards from your graveyard to your hand. (To mill a card, put the top card of your
//! library into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

const RATS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Rat),
    Filter::Whose(&Players::You),
]));

static SWARM: Effect = modify(
    Objects::Other(&RATS),
    &[Modification::plus_pt_by(
        &Amount::Count(&RATS),
        &Amount::Count(&RATS),
    )],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::AshcoatOfTheShadowSwarm
    .abilities(&[
        whenever_attacks(&SWARM).where_x(),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&SWARM)
            .in_paragraph_before()
            .where_x(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may(you(), &mill(you(), 4)),
            if_then(
                Condition::Did,
                &sequence(&[
                    Effect::ChooseCards {
                        player: you(),
                        among: cards_in(
                            Zone::Graveyard,
                            &you(),
                            Filter::All(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Subtype(Subtype::Rat),
                            ]),
                        ),
                        count: Amount::Fixed(2),
                        limit: PickLimit::UpTo,
                        prompt: Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
                    },
                    return_to_hand(those()),
                ]),
            ),
        ])),
    ])
    .card();
