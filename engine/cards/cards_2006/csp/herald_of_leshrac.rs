// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Leshrac {6}{B}
//! Creature — Avatar, 2/4
//!
//! Flying
//! Cumulative upkeep—Gain control of a land you don't control. (At the beginning of your upkeep,
//! put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each
//! age counter on it.)
//! This creature gets +1/+1 for each land you control but don't own.
//! When this creature leaves the battlefield, each player gains control of each land they own that
//! you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LANDS_YOU_DONT_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Not(&Filter::Whose(&Players::You)),
]));
static STEAL: Effect = sequence(&[
    choose(
        you(),
        LANDS_YOU_DONT_CONTROL,
        Prompt::new(Purpose::Choose).most(1),
    ),
    modify(
        those(),
        &[Modification::ControlBy(&Players::You)],
        Duration::Indefinite,
    ),
]);
static UPKEEP: Effect = Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
    each: &STEAL,
    limit: UpkeepLimit::OnceEach(LANDS_YOU_DONT_CONTROL),
}));
static STOLEN_LAND_OBJECTS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
    Filter::Not(&Filter::OwnedByController),
]));
static STOLEN_LANDS: Amount = Amount::Count(&STOLEN_LAND_OBJECTS);
static BONUS: LayerSpec = LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::plus_pt_by(&STOLEN_LANDS, &STOLEN_LANDS)],
};
static LANDS_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
]));
static RETURN_ONE: Effect = modify(
    Objects::Each,
    &[Modification::ControlBy(&Players::OwnerOf(Objects::Each))],
    Duration::Indefinite,
);
static RETURN_LANDS: Effect = for_each_object(LANDS_YOU_CONTROL, &RETURN_ONE);

pub static CARD: CardDef = Printed::HeraldOfLeshrac
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::cumulative_upkeep_action(&UPKEEP),
        Ability::static_ability(&BONUS),
        Ability::triggered(&Trigger::LEAVES).effect(&RETURN_LANDS),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
