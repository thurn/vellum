// Generated from the card store by `just card header`: notes go below the end marker.
//! Progenitor's Icon {3}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! {T}: Add one mana of any color.
//! {T}: The next spell of the chosen type you cast this turn can be cast as though it had flash.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProgenitorsIcon
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of_parts(&[CostPart::TAP])).effect(&Effect::Keyword(
            &KeywordEffect::NextSpell(NextSpellEffect::NextSpellMayFlash(NextSpellFlash {
                players: you(),
                flash: &RuleChange {
                    players: Players::You,
                    what: Governed::CastSpells(Filter::Chosen(ChosenKind::CreatureType)),
                    when: When::AsInstant,
                },
                cant_be_countered: false,
                enters_with: None,
            })),
        )),
    ])
    .card();
