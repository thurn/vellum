// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Heritage {1}{W}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "When this creature enters and at the beginning of your upkeep,
//! each player may put two +1/+1 counters on a creature they control. For each opponent who does,
//! you gain protection from that player until your next turn." (You can't be targeted, dealt
//! damage, or enchanted by anything controlled by that player.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PROTECTED_FROM_THAT_PLAYER: Effect = change_rule(
    &RuleChange {
        players: Players::You,
        what: Governed::PlayerProtection(Protection::THAT_PLAYER),
        when: When::AsUsual,
    },
    Duration::UntilYourNextTurn,
);

/// Every player chooses before any counter is put, and an opponent whose creature could get none has
/// not put any.
static OFFER: Effect = sequence(&[
    for_each_player(
        each_player(),
        &may_choose(
            that_player(),
            permanents_controlled_by(&Players::ThatPlayer, creature()),
            Prompt::new(Purpose::Choose).most(1),
        ),
    ),
    add_counters(those(), CounterKind::PlusOne, 2),
    for_each_player(
        each_opponent(),
        &if_then(
            Condition::AnyWasControlledBy(Objects::GotCounters, &Players::ThatPlayer),
            &PROTECTED_FROM_THAT_PLAYER,
        ),
    ),
]);

pub static CARD: CardDef = Printed::NobleHeritage
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0), Modification::grant(1)],
    })])
    .grants(&[
        when_enters(&OFFER),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&OFFER)
            .in_paragraph_before(),
    ])
    .card();
