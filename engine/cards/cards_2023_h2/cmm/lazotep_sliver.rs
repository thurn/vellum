// Generated from the card store by `just card header`: notes go below the end marker.
//! Lazotep Sliver {3}{B}
//! Creature — Zombie Sliver, 4/4
//!
//! Sliver creatures you control have afflict 2. (Whenever a creature with afflict 2 becomes
//! blocked, defending player loses 2 life.)
//! Whenever a nontoken Sliver you control dies, amass Slivers 2. (Put two +1/+1 counters on an Army
//! you control. It's also a Sliver. If you don't control an Army, create a 0/0 black Sliver Army
//! creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SLIVER_ARMY: CardDef = Token::SliverArmyToken.card();
const SLIVERS: Army = Army::new(Subtype::Sliver, &SLIVER_ARMY);
static NONTOKEN_SLIVER_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Sliver),
        Filter::Not(&Filter::Token),
        yours(),
    ])),
);

pub static CARD: CardDef = Printed::LazotepSliver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Sliver),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&NONTOKEN_SLIVER_DIES).effect(&amass(SLIVERS, 2)),
    ])
    .grants(&[Ability::afflict(2)])
    .card()
    .creating(&[&SLIVER_ARMY]);
