// Generated from the card store by `just card header`: notes go below the end marker.
//! Breach the Multiverse {5}{B}{B}
//! Sorcery
//!
//! Each player mills ten cards. For each player, choose a creature or planeswalker card in that
//! player's graveyard. Put those cards onto the battlefield under your control. Then each creature
//! you control becomes a Phyrexian in addition to its other types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PUT: PutOnto = onto_battlefield_under(those(), you());

pub static CARD: CardDef = Printed::BreachTheMultiverse
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(Players::EachPlayer, 10),
        Effect::Choice(ChoiceEffect::ChooseCardInEachGraveyard {
            players: Players::EachPlayer,
            among: Filter::AnyOf(&[creature(), Filter::Types(Types::PLANESWALKER)]),
            prompt: Prompt::new(Purpose::Choose).most(1),
        }),
        put_onto_battlefield(&PUT),
        modify(
            permanents(creature_you_control()),
            &[Modification::AddSubtype(Subtype::Phyrexian)],
            Duration::Indefinite,
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
