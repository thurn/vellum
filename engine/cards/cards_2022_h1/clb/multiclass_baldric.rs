// Generated from the card store by `just card header`: notes go below the end marker.
//! Multiclass Baldric {1}
//! Artifact — Equipment
//!
//! Equipped creature has lifelink if you control a Cleric, deathtouch if you control a Rogue, haste
//! if you control a Warrior, and flying if you control a Wizard.
//! As long as you have a full party, prevent all damage that would be dealt to equipped creature.
//! Equip {2}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

/// "If you control" a permanent of the creature type that `of` accepts.
const fn you_control(of: &'static Objects) -> Condition {
    Condition::Compare(Amount::Count(of), Comparison::AtLeast, Amount::Fixed(1))
}

static CLERIC: Objects = permanents(Filter::All(&[Filter::Subtype(Subtype::Cleric), yours()]));
static ROGUE: Objects = permanents(Filter::All(&[Filter::Subtype(Subtype::Rogue), yours()]));
static WARRIOR: Objects = permanents(Filter::All(&[Filter::Subtype(Subtype::Warrior), yours()]));
static WIZARD: Objects = permanents(Filter::All(&[Filter::Subtype(Subtype::Wizard), yours()]));

pub static CARD: CardDef = Printed::MulticlassBaldric
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(you_control(&CLERIC)),
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(you_control(&ROGUE)),
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(you_control(&WARRIOR)),
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(you_control(&WIZARD)),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                to: Some(Recipients::Permanents(Objects::AttachedTo)),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        })
        .only_if(&Condition::Compare(
            Amount::Party(Players::You),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        Ability::equip(mana("{2}")),
    ])
    .card();
