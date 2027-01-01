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
    .effect(&modify(
        target(),
        &[Modification::grant(0), Modification::grant(1)],
        Duration::EndOfTurn,
    ))])
    .grants(&[
        Ability::replacing(&Replacement::THIS_LEAVES_EXILED),
        EXILE_TRIGGER,
    ])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EXPRESSIONIST: &str = Card::ElementalExpressionist;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "the gained abilities end with the turn, so a later bounce returns the creature to hand",
    )
    .interaction(&[Card::LightningBolt])
    .hand(P0, &[Card::LightningBolt])
    .hand(P1, &[Prop::Removal])
    .battlefield(P0, &[Card::Mountain])
    .permanents(P0, &[Permanent::new(EXPRESSIONIST).tapped()])
    .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
    .actions(&[
        ME.casts(Card::LightningBolt),
        ME.targets_player(THEM),
        Resolve,
        Resolve,
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(Prop::Removal),
        Resolve,
        ME.has(Zone::Hand, EXPRESSIONIST, 1),
        ME.has(Zone::Exile, EXPRESSIONIST, 0),
    ])];
}
