// Generated from the card store by `just card header`: notes go below the end marker.
//! Ria Ivor, Bane of Bladehold {2}{W}{B}
//! Legendary Creature — Phyrexian Knight, 3/4
//!
//! Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end
//! of turn.)
//! At the beginning of combat on your turn, the next time target creature would deal combat damage
//! to one or more players this combat, prevent that damage. If damage is prevented this way, create
//! that many 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and "This token
//! can't block."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PHYREXIAN_MITE: CardDef = Token::PhyrexianMiteToken
    .abilities(&[
        Ability::toxic(1),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
    ])
    .card();

pub static CARD: CardDef = Printed::RiaIvorBaneOfBladehold
    .abilities(&[
        Ability::battle_cry(),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::creature())
            .effect(&prevent_next_combat_damage_to_players(target(), 2)),
        // "If damage is prevented this way".
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&Effect::CreateTokens {
            player: Players::You,
            token: &PHYREXIAN_MITE,
            count: Amount::Carried,
            arrival: Arrival::NONE,
        }),
    ])
    .card()
    .creating(&[&PHYREXIAN_MITE]);
