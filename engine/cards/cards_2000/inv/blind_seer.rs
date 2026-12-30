// Generated from the card store by `just card header`: notes go below the end marker.
//! Blind Seer {2}{U}{U}
//! Legendary Creature — Human Wizard, 3/3
//!
//! {1}{U}: Target spell or permanent becomes the color of your choice until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlindSeer
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{U}")))
        .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::Chosen {
                kind: ChosenKind::Color,
                set: true,
            }],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Blind Seer's color stays on the permanent the spell becomes, for the turn",
    )
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::BlindSeer, Card::Island, Card::Island])
    .battlefield(P1, &[Card::Forest, Card::Forest])
    .hand(P1, &[Card::GrizzlyBears])
    .actions(&[
        THEM.casts(Card::GrizzlyBears),
        ME.activates(Card::BlindSeer, 0),
        ME.targets(Card::GrizzlyBears),
        Resolve,
        ME.chooses_color(Colors::BLUE),
        THEM.colored(Zone::Stack, Card::GrizzlyBears, Colors::BLUE),
        Resolve,
        THEM.colored(Zone::Battlefield, Card::GrizzlyBears, Colors::BLUE),
        advance_to(3, TurnStep::Upkeep),
        THEM.colored(Zone::Battlefield, Card::GrizzlyBears, Colors::GREEN),
    ])];
}
