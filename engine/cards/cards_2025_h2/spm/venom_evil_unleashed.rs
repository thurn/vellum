// Generated from the card store by `just card header`: notes go below the end marker.
//! Venom, Evil Unleashed {4}{B}
//! Legendary Creature — Symbiote Villain, 4/5
//!
//! Deathtouch
//! {2}{B}, Exile this card from your graveyard: Put two +1/+1 counters on target creature. It gains
//! deathtouch until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomEvilUnleashed
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        add_counters(target(), CounterKind::PlusOne, 2),
        modify(
            target(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
