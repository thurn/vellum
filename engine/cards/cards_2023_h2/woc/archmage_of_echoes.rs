// Generated from the card store by `just card header`: notes go below the end marker.
//! Archmage of Echoes {4}{U}
//! Creature — Faerie Wizard, 4/4
//!
//! Flying, ward {2}
//! Whenever you cast a Faerie or Wizard permanent spell, copy it. (The copy becomes a token.)
// End of the generated card header.
// Provisional (unread 44082b9a9ac8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::PERMANENT),
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Faerie),
            Filter::Subtype(Subtype::Wizard),
        ]),
    ]),
);

pub static CARD: CardDef = Printed::ArchmageOfEchoes
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&TRIGGER_0).effect(&copy_spell_keeping_targets(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Archmage of Echoes copies a Faerie Miscreant spell")
                .interaction(&[Card::FaerieMiscreant])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::ArchmageOfEchoes, Card::Island])
                .hand(P0, &[Card::FaerieMiscreant])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::FaerieMiscreant),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::FaerieMiscreant,
                        count: 2,
                    }),
                ]),
        ];
}
