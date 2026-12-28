// Generated from the card store by `just card header`: notes go below the end marker.
//! Venser, Fervent Forger {4}{R}{R}
//! Legendary Creature — Human Sorcerer, 5/3
//!
//! Flash
//! When Venser enters, choose one —
//! • Copy target instant or sorcery spell an opponent controls twice. You may choose new targets
//! for the copies.
//! • Create two tokens that are copies of target permanent an opponent controls. They gain haste.
//! At the beginning of the next end step, sacrifice them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &copy_spell_times(target(), Amount::Fixed(2)),
        &[TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::EachOpponent)]),
        )],
    ),
    Mode::new(
        &sequence(&[
            create_copies_arriving(you(), target(), Amount::Fixed(2), None, &Arrival::NONE),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(1, those()),
        ]),
        &[TargetSpec::permanent(Filter::Whose(&Players::EachOpponent))],
    ),
]);

pub static CARD: CardDef = Printed::VenserFerventForger
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&MODAL),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
