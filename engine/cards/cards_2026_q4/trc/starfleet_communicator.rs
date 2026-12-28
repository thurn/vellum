// Generated from the card store by `just card header`: notes go below the end marker.
//! Starfleet Communicator {3}
//! Artifact — Communicator Equipment
//!
//! When you cast this spell, copy it. (The copy becomes a token.)
//! Equipped creature has "Whenever this creature attacks, draw X cards, then you may put up to X
//! land cards from your hand onto the battlefield tapped, where X is the number of other creatures
//! you control with a Communicator attached to them."
//! Equip {1}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of other creatures you control with a Communicator attached to them"
const LINKED: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::EquippedWith(&Filter::Subtype(Subtype::Communicator)),
]))));
pub static CARD: CardDef = Printed::StarfleetCommunicator
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&copy_spell_keeping_targets(this())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::equip(mana("{1}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .grants(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: LINKED,
        },
        Effect::ChooseCards {
            player: you(),
            among: cards_in(Zone::Hand, &you(), land()),
            count: LINKED,
            limit: PickLimit::UpTo,
            prompt: Prompt::new(Purpose::Look).places(Place::Battlefield, Place::None),
        },
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }),
    ]))])
    .card();
