// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrex
//! Land — Sphere
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Activate only if this land entered this turn.
//! {3}, {T}: Create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and "This
//! token can't block." (Players dealt combat damage by it also get a poison counter.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mirrex
static PHYREXIAN_MITE: CardDef = Token::PhyrexianMiteToken
    .abilities(&[
        Ability::toxic(1),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
    ])
    .card();

pub static CARD: CardDef = Printed::Mirrex
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1))
            .only_if(&Condition::EnteredThisTurn(this())),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &PHYREXIAN_MITE,
            1,
        )),
    ])
    .card()
    .creating(&[&PHYREXIAN_MITE]);
