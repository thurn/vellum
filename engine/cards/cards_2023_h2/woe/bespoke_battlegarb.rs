// Generated from the card store by `just card header`: notes go below the end marker.
//! Bespoke Battlegarb {1}{R}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered
//! the battlefield under your control this turn, attach this Equipment to up to one target creature
//! you control.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread d537e283192d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BespokeBattlegarb
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::EnteredMatching(&Filter::Not(&Filter::Types(Types::LAND))),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::equip(mana("{2}")),
    ])
    .flavor_words(&[FlavorWord::new(1, "Celebration")])
    .card();
