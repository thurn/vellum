// Generated from the card store by `just card header`: notes go below the end marker.
//! Runo Stromkirk {1}{U}{B}
//! Legendary Creature — Vampire Cleric, 1/4
//!
//! Flying
//! When Runo enters, put up to one target creature card from your graveyard on top of your library.
//! At the beginning of your upkeep, look at the top card of your library. You may reveal that card.
//! If a creature card with mana value 6 or greater is revealed this way, transform Runo.
//!
//! Krothuss, Lord of the Deep
//! Legendary Creature — Kraken Horror, 3/5
//!
//! Flying
//! Whenever Krothuss attacks, create a tapped and attacking token that's a copy of another target
//! attacking creature. If that creature is a Kraken, Leviathan, Octopus, or Serpent, create two of
//! those tokens instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BIG_CREATURE: Filter = Filter::All(&[creature(), mana_value_at_least(6)]);
const SEA_MONSTER: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Kraken),
    Filter::Subtype(Subtype::Leviathan),
    Filter::Subtype(Subtype::Octopus),
    Filter::Subtype(Subtype::Serpent),
]);
const COPIES: Amount = Amount::If {
    condition: &Condition::Is(target(), SEA_MONSTER),
    then: &Amount::Fixed(2),
    otherwise: &Amount::Fixed(1),
};

pub static CARD: CardDef = card_with_shape(
    Card::RunoStromkirk,
    PrintedShape::RunoStromkirk,
    &[
        Printed::RunoStromkirk
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::ENTERS)
                    .target(&TargetSpec::up_to_one(
                        TargetKind::GraveyardCard,
                        Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
                    ))
                    .effect(&put_into_library(target(), LibraryPosition::Top)),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &sequence(&[
                        look_at(you(), top_of_library(&Players::You, 1)),
                        may(
                            you(),
                            &sequence(&[
                                reveal(those()),
                                if_then(Condition::Is(those(), BIG_CREATURE), &transform(this())),
                            ]),
                        ),
                    ]),
                ),
            ]),
        Printed::KrothussLordOfTheDeep
            .keywords(Keywords::FLYING)
            .abilities(&[whenever_attacks(&create_copies_arriving(
                you(),
                target(),
                COPIES,
                None,
                &Arrival::attacking(Players::EachOpponent),
            ))
            .target(
                &TargetSpec::permanent(Filter::All(&[creature(), Filter::Attacking])).other(),
            )]),
    ],
);
