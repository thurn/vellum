// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathbonnet Sprout {G}
//! Creature — Fungus, 1/1
//!
//! At the beginning of your upkeep, mill a card. Then if there are three or more creature cards in
//! your graveyard, transform this creature. (To mill a card, put the top card of your library into
//! your graveyard.)
//!
//! Deathbonnet Hulk
//! Creature — Fungus Horror, 3/3
//!
//! At the beginning of your upkeep, you may exile a card from a graveyard. If a creature card was
//! exiled this way, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANY_GRAVEYARD: Objects = Objects::CardsIn {
    players: &each_player(),
    zones: &[Zone::Graveyard],
};

pub static CARD: CardDef = card_with_shape(
    Card::DeathbonnetSprout,
    PrintedShape::DeathbonnetSprout,
    &[
        Printed::DeathbonnetSprout
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &sequence(&[
                        mill(you(), 1),
                        if_then(
                            Condition::Compare(
                                Amount::Count(&cards_in(
                                    Zone::Graveyard,
                                    &Players::You,
                                    Filter::Types(Types::CREATURE),
                                )),
                                Comparison::AtLeast,
                                Amount::Fixed(3),
                            ),
                            &transform(this()),
                        ),
                    ]),
                ),
            ])
            .wordings(&[Wording::of(0).joined(&[Join::StopThen])]),
        Printed::DeathbonnetHulk.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .effect(&sequence(&[
            may_choose(you(), ANY_GRAVEYARD, Prompt::new(Purpose::Choose).most(1)),
            exile(those()),
            if_then(
                Condition::Is(those(), Filter::Types(Types::CREATURE)),
                &add_counters(this(), CounterKind::PlusOne, 1),
            ),
        ]))]),
    ],
);
