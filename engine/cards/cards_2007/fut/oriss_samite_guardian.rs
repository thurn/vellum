// Generated from the card store by `just card header`: notes go below the end marker.
//! Oriss, Samite Guardian {1}{W}{W}
//! Legendary Creature — Human Cleric, 1/3
//!
//! {T}: Prevent all damage that would be dealt to target creature this turn.
//! Grandeur — Discard another card named Oriss, Samite Guardian: Target player can't cast spells
//! this turn, and creatures that player controls can't attack this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CANT_CAST: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};

const CANT_ATTACK: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::Attack(permanents(creature())),
    when: When::Never,
};

pub static CARD: CardDef = Printed::OrissSamiteGuardian
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::To,
                false,
            )),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Named(
            "Oriss, Samite Guardian",
        ))]))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            change_rule(&CANT_CAST, Duration::EndOfTurn),
            change_rule(&CANT_ATTACK, Duration::EndOfTurn),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Grandeur")])
    .card();
