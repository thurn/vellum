// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaoslace {R}
//! Instant
//!
//! Target spell or permanent becomes red. (Its mana symbols remain unchanged.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Chaoslace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::SetColors(Colors::RED)],
            Duration::Indefinite,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Chaoslace turns a spell red before it enters")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P0, &[Card::Chaoslace, Card::Chaoslace])
            .hand(P1, &[Prop::Vanilla])
            .actions(&[
                THEM.casts(Prop::Vanilla),
                ME.casts(Card::Chaoslace),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.colored(Zone::Stack, Prop::Vanilla, Colors::RED),
            ]),
        Scenario::new("Chaoslace turns an opposing land red")
            .battlefield(P0, &[Card::Mountain])
            .battlefield(P1, &[Card::Island])
            .hand(P0, &[Card::Chaoslace])
            .actions(&[
                ME.casts(Card::Chaoslace),
                ME.targets(Card::Island),
                Resolve,
                THEM.colored(Zone::Battlefield, Card::Island, Colors::RED),
            ]),
    ];
}
