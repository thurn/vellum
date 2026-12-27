// Generated from the card store by `just card header`: notes go below the end marker.
//! Render Silent {W}{U}{U}
//! Instant
//!
//! Counter target spell. Its controller can't cast spells this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenderSilent
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            change_rule(
                &RuleChange {
                    players: Players::ControllerOf(target()),
                    what: Governed::CastSpells(Filter::Any),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLADE: &str = Prop::FlashCreature;

    /// Whether `player` can cast a second creature with flash from their hand.
    const fn can_cast(player: Player, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: player.seat(),
            zone: Zone::Hand,
            card: BLADE,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "the countered spell's controller can't cast spells for the rest of the turn",
    )
    .hand(P0, &[BLADE, BLADE])
    .battlefield(P0, &[Card::Swamp; 6])
    .hand(P1, &[Card::RenderSilent, BLADE])
    .battlefield(
        P1,
        &[
            Card::Plains,
            Card::Island,
            Card::Island,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
        ],
    )
    .library(P1, &[Card::Island])
    .actions(&[
        ME.casts(BLADE),
        ME.passes(),
        THEM.casts(Card::RenderSilent),
        Resolve,
        ME.has(Zone::Graveyard, BLADE, 1),
        can_cast(ME, false),
        advance_to(2, TurnStep::Upkeep),
        THEM.passes(),
        can_cast(ME, true),
    ])];
}
