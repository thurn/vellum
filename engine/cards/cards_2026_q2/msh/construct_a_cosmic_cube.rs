// Generated from the card store by `just card header`: notes go below the end marker.
//! Construct a Cosmic Cube {2}{B}
//! Enchantment — Plan
//!
//! Whenever you draw your second card each turn, create a 2/1 black Villain creature token with
//! menace and put a plan counter on this enchantment.
//! When the seventh plan counter is put on this enchantment, sacrifice it. When you do, you control
//! target opponent during their next turn. (You see all cards that player could see and make all
//! decisions for them.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Construct a Cosmic Cube
static VILLAIN: CardDef = Token::VillainToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::ConstructACosmicCube
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&sequence(&[
            create_tokens(you(), &VILLAIN, 1),
            add_counters(this(), CounterKind::Plan, 1),
        ])),
        Ability::triggered(&Trigger::counter_threshold(
            CounterKind::Plan,
            7,
            vellum_card::Subject::This,
        ))
        .effect(&sequence(&[
            sacrifice(this()),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::opponent())
            .effect(&control_player(target_player())),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&VILLAIN]);
