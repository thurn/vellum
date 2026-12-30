// Generated from the card store by `just card header`: notes go below the end marker.
//! Elrond of the White Council {3}{G}{U}
//! Legendary Creature — Elf Noble, 3/3
//!
//! Secret council — When Elrond enters, each player secretly votes for fellowship or aid, then
//! those votes are revealed. For each fellowship vote, the voter chooses a creature they control.
//! You gain control of each creature chosen this way, and they gain "This creature can't attack its
//! owner." Then for each aid vote, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FELLOWSHIP: u8 = 0;
const AID: u8 = 1;

pub static CARD: CardDef = Printed::ElrondOfTheWhiteCouncil
    .abilities(&[when_enters(&Effect::secret_vote(
        &["fellowship", "aid"],
        &sequence(&[
            Effect::for_each_vote(
                FELLOWSHIP,
                &choose(
                    that_player(),
                    permanents_controlled_by(&Players::ThatPlayer, creature()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
            ),
            modify(
                those(),
                &[Modification::Control, Modification::Grant(GrantIx::new(0))],
                Duration::Indefinite,
            ),
            // One placement of all the counters, so an effect that adds one counter adds one.
            Effect::AddCounters {
                objects: permanents_controlled_by(&Players::You, creature()),
                kind: CounterKind::PlusOne,
                count: Amount::Votes(AID),
            },
        ]),
    ))])
    .grants(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackItsOwner(Objects::This),
        when: When::Never,
    })])
    .card();
