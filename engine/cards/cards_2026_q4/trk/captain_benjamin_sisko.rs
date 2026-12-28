// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain Benjamin Sisko {1}{W}
//! Legendary Creature — Human Officer, 2/2
//!
//! At the beginning of your end step, create a 1/1 red Officer creature token for each dilemma
//! you've faced this turn.
//! {2}{W}{U}{B}{R}{G}, {T}: Exile the top five cards of your library. You may cast any number of
//! spells with mana value less than or equal to the number of Officers you control from among those
//! cards without paying their mana costs.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Captain Benjamin Sisko
static OFFICER: CardDef = Token::OfficerToken.card();

/// The number of Officers you control plus one: a spell "with mana value less than or equal to"
/// that number has less than this.
const MORE_THAN_OFFICERS: Amount = Amount::Plus(
    1,
    &Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Officer),
        Filter::Whose(&Players::You),
    ]))),
);

pub static CARD: CardDef = Printed::CaptainBenjaminSisko
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &create_tokens_arriving(
                you(),
                &OFFICER,
                Amount::Tally(Players::You, Tally::DilemmasFaced, Span::ThisTurn),
                Arrival::NONE,
            ),
        ),
        Ability::activated(Cost::of(mana("{2}{W}{U}{B}{R}{G}"), &[CostPart::TAP])).effect(
            &sequence(&[
                exile(top_of_library(&Players::You, 5)),
                may_cast_any_number_free(you(), those(), MORE_THAN_OFFICERS),
            ]),
        ),
    ])
    .card()
    .creating(&[&OFFICER]);
