// Generated from the card store by `just card header`: notes go below the end marker.
//! Indigo Faerie {1}{U}
//! Creature — Faerie Wizard, 1/1
//!
//! Flying
//! {U}: Target permanent becomes blue in addition to its other colors until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndigoFaerie
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}")))
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&modify(
            target(),
            &[Modification::AddColors(Colors::BLUE)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("activated ability adds blue to a green creature until end of turn")
                .at(1, P0, TurnStep::PostcombatMain)
                .battlefield(P0, &[Card::IndigoFaerie, Card::Island, Prop::GreenCreature])
                .actions(&[
                    ME.colored(Zone::Battlefield, Prop::GreenCreature, Colors::GREEN),
                    ME.activates(Card::IndigoFaerie, 0),
                    ME.targets(Prop::GreenCreature),
                    Resolve,
                    ME.colored(
                        Zone::Battlefield,
                        Prop::GreenCreature,
                        Colors::BLUE.union(Colors::GREEN),
                    ),
                    advance_to(2, TurnStep::Upkeep),
                    ME.colored(Zone::Battlefield, Prop::GreenCreature, Colors::GREEN),
                ]),
        ];
}
