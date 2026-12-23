// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man India {3}{G}{W}
//! Legendary Creature — Spider Human Hero, 4/4
//!
//! Web-slinging {1}{G}{W} (You may cast this spell for {1}{G}{W} if you also return a tapped
//! creature you control to its owner's hand.)
//! Pavitr's Sevā — Whenever you cast a creature spell, put a +1/+1 counter on target creature you
//! control. It gains flying until end of turn.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderManIndia
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        creature_you_control(),
    ))
    .effect(&sequence(&[
        add_counters(target(), CounterKind::PlusOne, 1),
        modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ),
    ]))])
    .casting(&[CastingOption::keyed(
        CostKeyword::WebSlinging,
        mana("{1}{G}{W}"),
    )])
    .flavor_words(&[FlavorWord::new(0, "Pavitr's Sevā")])
    .card();
