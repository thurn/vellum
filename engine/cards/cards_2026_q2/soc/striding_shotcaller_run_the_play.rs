// Generated from the card store by `just card header`: notes go below the end marker.
//! Striding Shotcaller {G}{U}
//! Creature — Troll Druid, 0/4
//!
//! Reach
//! Whenever one or more creatures you control deal combat damage to a player, this creature becomes
//! prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Run the Play {X}{G}{U}
//! Sorcery
//!
//! Put a +1/+1 counter on each of up to X target creatures. Those creatures gain flying until end
//! of turn. Draw a card.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_DAMAGE_TRIGGER: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

pub static CARD: CardDef = card_with_shape(
    Card::StridingShotcallerRunThePlay,
    PrintedShape::StridingShotcaller,
    &[
        Printed::StridingShotcaller
            .keywords(Keywords::REACH)
            .abilities(&[Ability::triggered(&CREATURE_DAMAGE_TRIGGER).effect(
                &Effect::SetPrepared {
                    objects: this(),
                    prepared: true,
                },
            )]),
        Printed::RunThePlay.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to_x(TargetKind::Permanent, creature()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
                draw(you(), 1),
            ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
