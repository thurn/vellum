// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciful Mandate {1}{W}
//! Instant
//!
//! Untap all creatures you control. If it's a combat phase, you may end the combat phase. (Remove
//! all attackers and blockers from combat. Exile all spells and abilities from the stack, including
//! this spell.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercifulMandate
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Untap(permanents(creature_you_control())),
        if_then(
            during(None, TurnPoint::Phase(TurnPhase::Combat)),
            &may(
                you(),
                &Effect::Keyword(&KeywordEffect::Combat(CombatEffect::EndCombatPhase)),
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Merciful Mandate untaps your creatures and ends the combat phase")
            .at(2, P1, TurnStep::BeginningOfCombat)
            .hand(P0, &[Card::MercifulMandate])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .permanents(P0, &[Permanent::new(Prop::Vanilla).tapped()])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.casts(Card::MercifulMandate),
                Resolve,
                ME.yes(),
                ME.tapped(Prop::Vanilla, 0),
                THEM.attacking(Prop::Vanilla, 0),
                ME.has(Zone::Exile, Card::MercifulMandate, 1),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
            ]),
        Scenario::new("Merciful Mandate cast in a main phase only untaps")
            .hand(P0, &[Card::MercifulMandate])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .permanents(P0, &[Permanent::new(Prop::Vanilla).tapped()])
            .actions(&[
                ME.casts(Card::MercifulMandate),
                Resolve,
                ME.tapped(Prop::Vanilla, 0),
                ME.has(Zone::Graveyard, Card::MercifulMandate, 1),
            ]),
    ];
}
