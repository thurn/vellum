// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Expressionist {U/R}{U/R}{U/R}{U/R}
//! Creature — Orc Wizard, 4/4
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, choose target creature you
//! control. Until end of turn, it gains "If this creature would leave the battlefield, exile it
//! instead of putting it anywhere else" and "When this creature is put into exile, create a 4/4
//! blue and red Elemental creature token." (Each instance of that ability triggers separately.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static ELEMENTAL: CardDef = Token::ElementalToken.card();

static EXILE_EFFECT: Effect = create_tokens(you(), &ELEMENTAL, 1);

const EXILE_TRIGGER_EVENT: Trigger = Trigger::of(
    TriggerEvent::PermanentOrCardPutIntoExile {
        from: ZoneSet::BATTLEFIELD,
    },
    Subject::This,
);

const EXILE_TRIGGER: Ability = Ability::triggered(&EXILE_TRIGGER_EVENT).effect(&EXILE_EFFECT);

pub static CARD: CardDef = Printed::ElementalExpressionist
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[creature(), yours()]),
    ))
    .effect(&sequence(&[
        exile_instead_if_it_leaves(target()),
        modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
    ]))])
    .grants(&[EXILE_TRIGGER])
    .card()
    .creating(&[&ELEMENTAL]);
