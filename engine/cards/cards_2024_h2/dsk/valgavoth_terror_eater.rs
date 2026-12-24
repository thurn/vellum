// Generated from the card store by `just card header`: notes go below the end marker.
//! Valgavoth, Terror Eater {6}{B}{B}{B}
//! Legendary Creature — Elder Demon, 9/9
//!
//! Flying, lifelink
//! Ward—Sacrifice three nonland permanents.
//! If a card you didn't control would be put into an opponent's graveyard from anywhere, exile it
//! instead.
//! During your turn, you may play cards exiled with Valgavoth. If you cast a spell this way, pay
//! life equal to its mana value rather than pay its mana cost.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A card an opponent owns, so that it would go to that player's graveyard, that you didn't
/// control where it is. A card in a hand or a library, which nobody controls, is one.
static NOT_YOURS: Filter = Filter::All(&[
    Filter::Owned(&Players::EachOpponent),
    Filter::Not(&Filter::Token),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

static PLAY_EXILED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastExiledWithThis {
        flash: false,
        any_mana: false,
        lands: true,
        pay_life: true,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::ValgavothTerrorEater
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Not(&Filter::Types(Types::LAND)),
            3,
        )])),
        Ability::replacing(&Replacement::put_into(
            &NOT_YOURS,
            Zone::Graveyard,
            Zone::Exile,
        )),
        Ability::rule_change(&PLAY_EXILED).only_if(&Condition::TurnOf(Players::You)),
    ])
    .card();
