// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel Sarah Lyons {3}{R}{W}
//! Legendary Creature — Human Knight, 4/4
//!
//! Haste
//! As long as an artifact entered the battlefield under your control this turn, creatures you
//! control get +2/+2.
//! Battalion — Whenever Sentinel Sarah Lyons and at least two other creatures attack, Sentinel
//! Sarah Lyons deals damage equal to the number of artifacts you control to target player.
// End of the generated card header.
// Provisional (unread 5fcd379e6e83, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentinelSarahLyons
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: Some(Condition::Compare(
                Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&Trigger::BATTALION)
            .battalion()
            .target(&TargetSpec::player())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
