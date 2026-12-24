// Generated from the card store by `just card header`: notes go below the end marker.
//! Bruse Tarl, Roving Rancher {2}{R}{W}
//! Legendary Creature — Human Warrior, 4/3
//!
//! Oxen you control have double strike.
//! Whenever Bruse Tarl enters or attacks, exile the top card of your library. If it's a land card,
//! create a 2/2 white Ox creature token. Otherwise, you may cast it until the end of your next
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Bruse Tarl, Roving Rancher
static OX: CardDef = Token::OxToken.card();

/// "Exile the top card of your library. If it's a land card, create a 2/2 white Ox creature
/// token. Otherwise, you may cast it until the end of your next turn."
static EXILE_THE_TOP_CARD: Effect = sequence(&[
    exile(top_of_library(&you(), 1)),
    if_else(
        Condition::Is(those(), Filter::Types(Types::LAND)),
        &create_tokens(you(), &OX, 1),
        &permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN,
        ),
    ),
]);

pub static CARD: CardDef = Printed::BruseTarlRovingRancher
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Subtype(Subtype::Ox), yours()])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
        }),
        Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS)).effect(&EXILE_THE_TOP_CARD),
    ])
    .card()
    .creating(&[&OX]);
