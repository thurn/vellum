// Generated from the card store by `just card header`: notes go below the end marker.
//! Kestia, the Cultivator {1}{G}{W}{U}
//! Legendary Enchantment Creature — Nymph, 4/4
//!
//! Bestow {3}{G}{W}{U} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Enchanted creature gets +4/+4.
//! Whenever an enchanted creature or enchantment creature you control attacks, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An enchanted creature or enchantment creature you control", by anyone's Aura.
const ATTACKER: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Enchanted { ours: false },
        ]),
        Filter::All(&[
            Filter::Types(Types::ENCHANTMENT),
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

const FACE: Face = Printed::KestiaTheCultivator
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 4)],
        }),
        Ability::triggered(&ATTACKER).effect(&draw(you(), 1)),
    ])
    .casting(&[CastingOption::bestow(mana("{3}{G}{W}{U}"))]);

pub static CARD: CardDef = card(Card::KestiaTheCultivator, &[FACE, FACE.bestowed()]);
