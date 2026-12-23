// Generated from the card store by `just card header`: notes go below the end marker.
//! Koh, the Face Stealer {4}{B}{B}
//! Legendary Creature — Shapeshifter Spirit, 6/6
//!
//! When Koh enters, exile up to one other target creature.
//! Whenever another nontoken creature dies, you may exile it.
//! Pay 1 life: Choose a creature card exiled with Koh.
//! Koh has all activated and triggered abilities of the last chosen card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANOTHER_NONTOKEN_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::All(&[creature(), Filter::Not(&Filter::Token)])),
);

static STEAL_FACE: Effect = sequence(&[
    choose(
        you(),
        matching(&Objects::ExiledWithThis, creature()),
        Prompt::new(Purpose::Choose).most(1),
    ),
    Effect::ChooseFor(those()),
]);

static LAST_CHOSEN: Lent = Lent {
    from: LentFrom::LastChosen,
    which: Lends::ActivatedAndTriggered,
};

static HAS_ITS_ABILITIES: LayerSpec = LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[Modification::Lend(&LAST_CHOSEN)],
};

pub static CARD: CardDef = Printed::KohTheFaceStealer
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()).other())
            .effect(&exile_linked(target())),
        Ability::triggered(&ANOTHER_NONTOKEN_DIES).effect(&may(
            you(),
            &exile_linked(Objects::TriggeredOnIn(Zone::Graveyard)),
        )),
        Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::Life(1)])).effect(&STEAL_FACE),
        Ability::static_ability(&HAS_ITS_ABILITIES),
    ])
    .card();
