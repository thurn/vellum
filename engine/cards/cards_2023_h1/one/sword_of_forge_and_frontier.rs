// Generated from the card store by `just card header`: notes go below the end marker.
//! Sword of Forge and Frontier {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has protection from red and from green.
//! Whenever equipped creature deals combat damage to a player, exile the top two cards of your
//! library. You may play those cards this turn. You may play an additional land this turn.
//! Equip {2}
// End of the generated card header.
// Provisional (unread ccb6605a765e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::SwordOfForgeAndFrontier
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddProtection(Protection::Colors(Colors::RED)),
                Modification::AddProtection(Protection::Colors(Colors::GREEN)),
            ],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::ExtraLandPlays(1),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
