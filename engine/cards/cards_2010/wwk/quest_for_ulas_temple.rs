// Generated from the card store by `just card header`: notes go below the end marker.
//! Quest for Ula's Temple {U}
//! Enchantment
//!
//! At the beginning of your upkeep, you may look at the top card of your library. If it's a
//! creature card, you may reveal it and put a quest counter on this enchantment.
//! At the beginning of each end step, if there are three or more quest counters on this
//! enchantment, you may put a Kraken, Leviathan, Octopus, or Serpent creature card from your hand
//! onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SEA_MONSTER_CARDS: Objects = cards_in(
    Zone::Hand,
    &Players::You,
    Filter::All(&[
        creature(),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Kraken),
            Filter::Subtype(Subtype::Leviathan),
            Filter::Subtype(Subtype::Octopus),
            Filter::Subtype(Subtype::Serpent),
        ]),
    ]),
);

pub static CARD: CardDef = Printed::QuestForUlasTemple
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&may(
            you(),
            &sequence(&[
                look_at(you(), top_of_library(&Players::You, 1)),
                if_then(
                    Condition::Is(those(), creature()),
                    &may(
                        you(),
                        &sequence(&[reveal(those()), add_counters(this(), CounterKind::Quest, 1)]),
                    ),
                ),
            ]),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Quest),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&sequence(&[
                may_choose_hidden(
                    you(),
                    SEA_MONSTER_CARDS,
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
    ])
    .card();
