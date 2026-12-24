// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter, Misanthropic Guide {1}{B}{R}{G}
//! Legendary Creature — Human Warlock, 3/4
//!
//! Ward {2}
//! At the beginning of your upkeep, each player draws two cards.
//! Delirium — As long as there are four or more card types among cards in your graveyard, each
//! opponent's maximum hand size is equal to seven minus the number of those card types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CARD_TYPES: Amount = Amount::CardTypesAmong(&graveyard_of(&Players::You));

/// The card types are those of your graveyard, whoever's hand size it is.
static FEWER_CARDS: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::MaximumHandSize(HandSize::SevenMinus(&CARD_TYPES)),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::WinterMisanthropicGuide
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&draw(each_player(), 2)),
        Ability::rule_change(&FEWER_CARDS).only_if(&Condition::Compare(
            CARD_TYPES,
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
    ])
    .flavor_words(&[FlavorWord::new(2, "Delirium")])
    .card();
