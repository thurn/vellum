// Generated from the card store by `just card header`: notes go below the end marker.
//! Vulshok Factory {2}{R}
//! Artifact
//!
//! {T}: Add {R}. Put a charge counter on this artifact.
//! {2}{R}, {T}, Sacrifice this artifact: Create an X/X colorless Golem artifact creature token with
//! haste, where X is the number of charge counters on Vulshok Factory. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 2eafd05aaa6f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vulshok Factory
use vellum_card::SizedTokens;
static GOLEM: CardDef = Token::GolemToken
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_GOLEM: SizedTokens = SizedTokens {
    player: you(),
    token: &GOLEM,
    count: Amount::Fixed(1),
    size: Amount::Counters(Objects::This, CounterKind::Charge),
};

pub static CARD: CardDef = Printed::VulshokFactory
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::one(ManaColor::Red)),
                add_counters(this(), CounterKind::Charge, 1),
            ]),
        ),
        Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .where_x()
        .effect(&Effect::CreateSizedTokens(&SIZED_GOLEM)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&GOLEM]);
