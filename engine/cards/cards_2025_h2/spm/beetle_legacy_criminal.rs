// Generated from the card store by `just card header`: notes go below the end marker.
//! Beetle, Legacy Criminal {3}{U}
//! Legendary Creature — Human Rogue Villain, 3/3
//!
//! Flying
//! {1}{U}, Exile this card from your graveyard: Put a +1/+1 counter on target creature. It gains
//! flying until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeetleLegacyCriminal
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{U}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .as_a_sorcery()
    .in_graveyard()
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        add_counters(target(), CounterKind::PlusOne, 1),
        modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
