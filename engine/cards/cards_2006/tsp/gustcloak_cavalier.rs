// Generated from the card store by `just card header`: notes go below the end marker.
//! Gustcloak Cavalier {3}{W}{W}
//! Creature — Human Knight, 2/2
//!
//! Flanking (Whenever a creature without flanking blocks this creature, the blocking creature gets
//! -1/-1 until end of turn.)
//! Whenever this creature attacks, you may tap target creature.
//! Whenever this creature becomes blocked, you may untap this creature and remove it from combat.
// End of the generated card header.
// Provisional (unread 1d10fc2c9572, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

pub static CARD: CardDef = Printed::GustcloakCavalier
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::creature())
            .effect(&may(you(), &Effect::Tap(target()))),
        Ability::triggered(&Trigger::BECOMES_BLOCKED).effect(&may(
            you(),
            &sequence(&[
                Effect::Untap(this()),
                Effect::Keyword(&KeywordEffect::Combat(CombatEffect::RemoveFromCombat(
                    this(),
                ))),
            ]),
        )),
        Ability::flanking(),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
