// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of the Mind {U}{U}
//! Creature — Human Wizard, 1/2
//!
//! {U}, {T}: Choose target opponent who has at least two more cards in hand than you do as you
//! activate this ability. Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Who has at least two more cards in hand than you do".
const TWO_MORE_CARDS: Condition = Condition::Compare(
    Amount::Count(&cards_in(Zone::Hand, &Players::ThatPlayer, Filter::Any)),
    Comparison::AtLeast,
    Amount::Plus(
        2,
        &Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
    ),
);

pub static CARD: CardDef = Printed::KeeperOfTheMind
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent().only_as_chosen(&TWO_MORE_CARDS))
            .effect(&draw(you(), 1))],
    )
    .card();
