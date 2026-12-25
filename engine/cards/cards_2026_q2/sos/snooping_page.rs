// Generated from the card store by `just card header`: notes go below the end marker.
//! Snooping Page {1}{W}{B}
//! Creature — Human Cleric, 2/3
//!
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this creature
//! can't be blocked this turn.
//! Whenever this creature deals combat damage to a player, you draw a card and lose 1 life.
// End of the generated card header.
// Provisional (unread 5ae221f992d7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
        ])
    },
);

pub static CARD: CardDef = Printed::SnoopingPage
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Repartee")])
    .card();
