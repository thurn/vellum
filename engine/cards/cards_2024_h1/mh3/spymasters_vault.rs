// Generated from the card store by `just card header`: notes go below the end marker.
//! Spymaster's Vault
//! Land
//!
//! This land enters tapped unless you control a Swamp.
//! {T}: Add {B}.
//! {B}, {T}: Target creature you control connives X, where X is the number of creatures that died
//! this turn. (Draw X cards, then discard X cards. Put a +1/+1 counter on that creature for each
//! nonland card discarded this way.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

/// "Target creature you control connives X, where X is the number of creatures that died this
/// turn."
static CONNIVE_X: KeywordEffect = KeywordEffect::Connive {
    objects: target(),
    count: Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
};

pub static CARD: CardDef = Printed::SpymastersVault
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Subtype(Subtype::Swamp),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&Effect::Keyword(&CONNIVE_X)),
    ])
    .card();
