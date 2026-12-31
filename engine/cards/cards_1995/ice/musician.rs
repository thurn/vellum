// Generated from the card store by `just card header`: notes go below the end marker.
//! Musician {2}{U}
//! Creature — Human Wizard, 1/3
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! {T}: Put a music counter on target creature. If it doesn't have "At the beginning of your
//! upkeep, destroy this creature unless you pay {1} for each music counter on it," it gains that
//! ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MUSIC: Amount = Amount::Counters(Objects::This, CounterKind::Music);

pub static CARD: CardDef = Printed::Musician
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Music, 1),
                if_then(
                    Condition::Not(&Condition::HasGranted {
                        object: target(),
                        ability: GrantIx::new(0),
                    }),
                    &modify(target(), &[Modification::grant(0)], Duration::Indefinite),
                ),
            ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &destroy(this()),
            you(),
            Cost::part(&CostPart::GenericFor(&MUSIC)),
        )),
    ])
    .card();
