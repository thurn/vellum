// Generated from the card store by `just card header`: notes go below the end marker.
//! Paleontologist's Pick-Axe {2}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, draw a card, then discard a card.
//! Equip {1}
//! Craft with one or more creatures {5} ({5}, Exile this artifact, Exile one or more creatures you
//! control and/or creature cards from your graveyard: Return this card transformed under its
//! owner's control. Craft only as a sorcery.)
//!
//! Dinosaur Headdress
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! As this Equipment becomes attached to a creature, choose an exiled creature card used to craft
//! this Equipment.
//! Equipped creature is a copy of the last chosen card.
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static EQUIPPED_ATTACKS: Trigger = Trigger::of(TriggerEvent::Attacks, Subject::AttachedTo);

pub static CARD: CardDef = card_with_shape(
    Card::PaleontologistsPickAxe,
    PrintedShape::PaleontologistsPickAxe,
    &[
        Printed::PaleontologistsPickAxe.abilities(&[
            Ability::triggered(&EQUIPPED_ATTACKS)
                .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
            Ability::equip(mana("{1}")),
            Ability::craft(Cost::of(
                mana("{5}"),
                &CostPart::craft(Chosen::materials(creature(), Measure::AtLeast(1))),
            )),
        ]),
        Printed::DinosaurHeaddress.abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::permanent(creature_you_control()))
                .effect(&Effect::Attach {
                    objects: this(),
                    to: target(),
                }),
            Ability::replacing(&Replacement::choose_as_attached(
                &creature(),
                Objects::Matching(&Objects::ExiledWithThis, creature()),
            )),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::CopyEntryChoice],
            }),
            Ability::equip(mana("{2}")),
        ]),
    ],
);
