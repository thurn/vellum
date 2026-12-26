// Generated from the card store by `just card header`: notes go below the end marker.
//! All-Seeing Arbiter {4}{U}{U}
//! Creature — Avatar, 5/4
//!
//! Flying
//! Whenever this creature enters or attacks, draw two cards, then discard a card.
//! Whenever you discard a card, target creature an opponent controls gets -X/-0 until your next
//! turn, where X is the number of different mana values among cards in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static DRAW_THEN_DISCARD: Effect = sequence(&[draw(you(), 2), discard(you(), 1)]);

const GRAVEYARD: Objects = cards_in(Zone::Graveyard, &Players::You, Filter::Any);

pub static CARD: CardDef = Printed::AllSeeingArbiter
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&DRAW_THEN_DISCARD),
        whenever_attacks(&DRAW_THEN_DISCARD).in_paragraph_before(),
        Ability::triggered(&Trigger::discards(Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&modify(
                target(),
                &[Modification::ModifyPtBy {
                    power: &Amount::Distinct(Quality::ManaValue, &GRAVEYARD),
                    toughness: &Amount::Fixed(0),
                    signs: PtSigns::Minus,
                }],
                Duration::UntilYourNextTurn,
            )),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card();
