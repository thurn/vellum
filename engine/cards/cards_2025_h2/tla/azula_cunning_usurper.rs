// Generated from the card store by `just card header`: notes go below the end marker.
//! Azula, Cunning Usurper {2}{U}{B}{B}
//! Legendary Creature — Human Noble Rogue, 4/4
//!
//! Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)
//! When Azula enters, target opponent exiles a nontoken creature they control, then they exile a
//! nonland card from their graveyard.
//! During your turn, you may cast cards exiled with Azula and you may cast them as though they had
//! flash. Mana of any type can be spent to cast those spells.
// End of the generated card header.
// Provisional (oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may cast cards exiled with Azula and you may cast them as though they had flash. Mana of
/// any type can be spent to cast those spells."
static CAST_EXILED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastExiledWithThis {
        flash: true,
        any_mana: true,
        lands: false,
        pay_life: false,
    },
    when: When::AsUsual,
};

/// "They exile a card ...": the pick of one object that goes to exile.
const EXILES: Prompt = Prompt::new(Purpose::Choose)
    .most(1)
    .places(Place::Exile, Place::None);

pub static CARD: CardDef = Printed::AzulaCunningUsurper
    .abilities(&[
        firebending(2),
        when_enters(&sequence(&[
            choose(
                target_player(),
                permanents_controlled_by(&target_player(), Filter::All(&[nontoken(), creature()])),
                EXILES,
            ),
            exile_linked(those()),
            choose(
                target_player(),
                cards_in(Zone::Graveyard, &target_player(), nonland()),
                EXILES,
            ),
            exile_linked(those()),
        ]))
        .target(&TargetSpec::opponent()),
        Ability::rule_change(&CAST_EXILED).only_if(&Condition::TurnOf(Players::You)),
    ])
    .card();
