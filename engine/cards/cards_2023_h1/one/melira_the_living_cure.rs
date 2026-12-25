// Generated from the card store by `just card header`: notes go below the end marker.
//! Melira, the Living Cure {G}{W}
//! Legendary Creature — Human Scout, 3/3
//!
//! If you would get one or more poison counters, instead you get one poison counter and you can't
//! get additional poison counters this turn.
//! Exile Melira: Choose another target creature or artifact. When it's put into a graveyard this
//! turn, return that card to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NO_MORE_POISON: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GetCounters(CounterKind::Poison),
    when: When::Never,
};

pub static CARD: CardDef = Printed::MeliraTheLivingCure
    .abilities(&[
        Ability::replacing(&Replacement::counters_got(
            Players::You,
            CounterKind::Poison,
            Rewrite::OneThenChangeRule,
        ))
        .effect(&change_rule(&NO_MORE_POISON, Duration::EndOfTurn)),
        Ability::activated(Cost::of_parts(&[CostPart::This(CostAction::Exile)]))
            .target(
                &TargetSpec::permanent(Filter::Types(Types::CREATURE.union(Types::ARTIFACT)))
                    .other(),
            )
            .effect(&delay_with(2, target())),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Any),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&return_to_battlefield(Objects::TriggeredOnIn(
            Zone::Graveyard,
        ))),
    ])
    .card();
