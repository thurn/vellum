// Generated from the card store by `just card header`: notes go below the end marker.
//! Metallurgic Summonings {3}{U}{U}
//! Enchantment
//!
//! Whenever you cast an instant or sorcery spell, create an X/X colorless Construct artifact
//! creature token, where X is that spell's mana value.
//! {3}{U}{U}, Exile this enchantment: Return all instant and sorcery cards from your graveyard to
//! your hand. Activate only if you control six or more artifacts.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

// Token printings as made by: Metallurgic Summonings
static CONSTRUCT: CardDef = Token::ConstructTokenCXX
    .abilities(&[Ability::sized_by_x()])
    .card();

static SIZED_CONSTRUCT: SizedTokens = SizedTokens {
    player: you(),
    token: &CONSTRUCT,
    count: Amount::Fixed(1),
    size: Amount::ManaValue(Objects::TriggeredOn),
};

const SIX_ARTIFACTS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(6),
);

pub static CARD: CardDef = Printed::MetallurgicSummonings
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .where_x()
            .effect(&Effect::CreateSizedTokens(&SIZED_CONSTRUCT)),
        Ability::activated(Cost::of(mana("{3}{U}{U}"), &[CostPart::EXILE]))
            .only_if(&SIX_ARTIFACTS)
            .effect(&return_to_hand(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            ))),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card()
    .creating(&[&CONSTRUCT]);
