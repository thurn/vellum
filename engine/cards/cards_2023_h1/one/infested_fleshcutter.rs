// Generated from the card store by `just card header`: notes go below the end marker.
//! Infested Fleshcutter {1}{W}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0.
//! Whenever equipped creature attacks, create a 1/1 colorless Phyrexian Mite artifact creature
//! token with toxic 1 and "This token can't block." (Players dealt combat damage by it also get a
//! poison counter.)
//! Equip {2}{W}
// End of the generated card header.
// Provisional (unread 445127ada988, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Infested Fleshcutter
static PHYREXIAN_MITE: CardDef = Token::PhyrexianMiteToken
    .abilities(&[
        Ability::toxic(1),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
    ])
    .card();

pub static CARD: CardDef = Printed::InfestedFleshcutter
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&create_tokens(you(), &PHYREXIAN_MITE, 1)),
        Ability::equip(mana("{2}{W}")),
    ])
    .card()
    .creating(&[&PHYREXIAN_MITE]);
