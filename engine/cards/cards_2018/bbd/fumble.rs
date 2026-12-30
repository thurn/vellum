// Generated from the card store by `just card header`: notes go below the end marker.
//! Fumble {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand. Gain control of all Auras and Equipment that were
//! attached to it, then attach them to another creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The Auras and Equipment that were attached to the returned creature.
static ATTACHMENTS: Objects = Objects::WasAttachedToTarget(
    vellum_card::SpecIx::new(0),
    &Filter::AnyOf(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Subtype(Subtype::Equipment),
    ]),
);

pub static CARD: CardDef = Printed::Fumble
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            modify(ATTACHMENTS, &[Modification::Control], Duration::Indefinite),
            if_then(
                Condition::Compare(
                    Amount::Count(&ATTACHMENTS),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &sequence(&[
                    choose(
                        you(),
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::OneOf(&target())),
                            enchantable_by_all(&ATTACHMENTS),
                        ])),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    attach(ATTACHMENTS, those()),
                ]),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(0, Reference::It)])])
    .card();
