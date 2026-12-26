// Generated from the card store by `just card header`: notes go below the end marker.
//! Graveyard Trespasser {2}{B}
//! Creature — Human Werewolf, 3/3
//!
//! Ward—Discard a card.
//! Whenever this creature enters or attacks, exile up to one target card from a graveyard. If a
//! creature card was exiled this way, each opponent loses 1 life and you gain 1 life.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Graveyard Glutton
//! Creature — Werewolf, 4/4
//!
//! Ward—Discard a card.
//! Whenever this creature enters or attacks, exile up to two target cards from graveyards. For each
//! creature card exiled this way, each opponent loses 1 life and you gain 1 life.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

static EXILED_CREATURES: Objects = matching(&Objects::Those, Filter::Types(Types::CREATURE));

const WARD_DISCARD: Ability = Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)]));

pub static CARD: CardDef = card_with_shape(
    Card::GraveyardTrespasser,
    PrintedShape::GraveyardTrespasser,
    &[
        Printed::GraveyardTrespasser.abilities(&[
            WARD_DISCARD,
            Ability::triggered(&ENTERS_OR_ATTACKS)
                .target(&TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::Any,
                ))
                .effect(&sequence(&[
                    exile(target()),
                    if_then(
                        Condition::Is(those(), Filter::Types(Types::CREATURE)),
                        &sequence(&[lose_life(each_opponent(), 1), gain_life(you(), 1)]),
                    ),
                ])),
            Ability::daybound(),
        ]),
        Printed::GraveyardGlutton.abilities(&[
            WARD_DISCARD,
            Ability::triggered(&ENTERS_OR_ATTACKS)
                .target(&TargetSpec::up_to(
                    2,
                    TargetKind::GraveyardCard,
                    Filter::Any,
                ))
                .effect(&sequence(&[
                    exile(target()),
                    Effect::LoseLife {
                        player: Players::EachOpponent,
                        amount: Amount::Count(&EXILED_CREATURES),
                    },
                    Effect::GainLife {
                        player: Players::You,
                        amount: Amount::Count(&EXILED_CREATURES),
                    },
                ])),
            Ability::nightbound(),
        ]),
    ],
);
