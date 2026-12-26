// Generated from the card store by `just card header`: notes go below the end marker.
//! Egon, God of Death {2}{B}
//! Legendary Creature — God, 6/6
//!
//! Deathtouch
//! At the beginning of your upkeep, exile two cards from your graveyard. If you can't, sacrifice
//! Egon and draw a card.
//!
//! Throne of Death {B}
//! Legendary Artifact
//!
//! At the beginning of your upkeep, mill a card.
//! {2}{B}, {T}, Exile a creature card from your graveyard: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARDS_IN_YOURS: Objects = cards_in(Zone::Graveyard, &Players::You, Filter::Any);

pub static CARD: CardDef = card_with_shape(
    Card::EgonGodOfDeath,
    PrintedShape::EgonGodOfDeath,
    &[
        Printed::EgonGodOfDeath
            .keywords(Keywords::DEATHTOUCH)
            .abilities(&[Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                &if_else(
                    Condition::Compare(
                        Amount::Count(&CARDS_IN_YOURS),
                        Comparison::AtLeast,
                        Amount::Fixed(2),
                    ),
                    &sequence(&[
                        choose_cards_among(you(), CARDS_IN_YOURS, 2),
                        exile(those()),
                    ]),
                    &sequence(&[sacrifice(this()), draw(you(), 1)]),
                ),
            )]),
        Printed::ThroneOfDeath.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&mill(you(), 1)),
            Ability::activated(Cost::of(
                mana("{2}{B}"),
                &[
                    CostPart::TAP,
                    CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::CREATURE)),
                ],
            ))
            .effect(&draw(you(), 1)),
        ]),
    ],
);
