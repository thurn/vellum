// Generated from the card store by `just card header`: notes go below the end marker.
//! Minthara, Merciless Soul {2}{W}{B}
//! Legendary Creature — Elf Cleric, 2/2
//!
//! Minthara has ward {X}, where X is the number of experience counters you have.
//! At the beginning of your end step, if a permanent you controlled left the battlefield this turn,
//! you get an experience counter.
//! Creatures you control get +1/+0 for each experience counter you have.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of experience counters you have."
static EXPERIENCE: Amount = Amount::PlayerCounters(Players::You, CounterKind::Experience);

pub static CARD: CardDef = Printed::MintharaMercilessSoul
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::PermanentsLeft, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_player_counters(you(), CounterKind::Experience, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &EXPERIENCE,
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
    ])
    .grants(&[Ability::ward(Cost::part(&CostPart::GenericFor(
        &EXPERIENCE,
    )))])
    .card();
