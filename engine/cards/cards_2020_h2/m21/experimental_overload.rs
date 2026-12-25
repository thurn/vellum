// Generated from the card store by `just card header`: notes go below the end marker.
//! Experimental Overload {2}{U}{R}
//! Sorcery
//!
//! Create an X/X blue and red Weird creature token, where X is the number of instant and sorcery
//! cards in your graveyard. Then you may return an instant or sorcery card from your graveyard to
//! your hand. Exile Experimental Overload.
// End of the generated card header.
// Provisional (unread 9bff0c467445, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Experimental Overload
use vellum_card::SizedTokens;
static WEIRD: CardDef = Token::WeirdToken.abilities(&[Ability::sized_by_x()]).card();
static SIZED_WEIRD: SizedTokens = SizedTokens {
    player: you(),
    token: &WEIRD,
    count: Amount::Fixed(1),
    size: Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
    )),
};

pub static CARD: CardDef = Printed::ExperimentalOverload
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        Effect::CreateSizedTokens(&SIZED_WEIRD),
        sequence(&[
            may_choose(
                you(),
                cards_in(
                    Zone::Graveyard,
                    &you(),
                    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ]),
        exile(this()),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen, Join::Stop])])
    .card()
    .creating(&[&WEIRD]);
