// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Nidhogg {2}{B}
//! Legendary Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature is a black Dragon with base power and toughness 4/2, has flying and
//! deathtouch, and is goaded. (It attacks each combat if able and attacks a player other than you
//! if able.)
//! When Eye of Nidhogg is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{ColorWords, SubtypeWord};

pub static CARD: CardDef = Printed::EyeOfNidhogg
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetColorWords(ColorWords::new(Colors::BLACK)),
                Modification::SetSubtypeWord(SubtypeWord::new(Subtype::Dragon)),
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(2)),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::DEATHTOUCH)),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GoadedMatching(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .wordings(&[Wording::of(3).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

