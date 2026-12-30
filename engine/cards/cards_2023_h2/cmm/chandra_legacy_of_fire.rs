// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Legacy of Fire {4}{R}
//! Legendary Planeswalker — Chandra, loyalty 3
//!
//! At the beginning of your end step, Chandra deals X damage to each opponent, where X is the
//! number of planeswalkers you control.
//! +1: Add {R} for each planeswalker you control.
//! 0: Remove a loyalty counter from each of any number of permanents you control. Exile that many
//! cards from the top of your library. You may play them this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PLANESWALKERS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::PLANESWALKER),
    yours(),
])));
const WITH_LOYALTY: Objects = permanents(Filter::All(&[
    with_counters_at_least(CounterKind::Loyalty, 1),
    yours(),
]));

pub static CARD: CardDef = Printed::ChandraLegacyOfFire
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: PLANESWALKERS,
            }),
        // A loyalty ability is never a mana ability, so it uses the stack.
        Ability::activated(Cost::loyalty(1)).effect(&add_mana_of_kind(
            you(),
            ManaColor::Red,
            PLANESWALKERS,
        )),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            choose_any_number(you(), WITH_LOYALTY, Prompt::new(Purpose::Choose)),
            remove_counters(those(), CounterKind::Loyalty, 1),
            exile(top_of_library_amount(&you(), &Amount::ThatMany)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();
