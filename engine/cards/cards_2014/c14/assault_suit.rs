// Generated from the card store by `just card header`: notes go below the end marker.
//! Assault Suit {4}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2, has haste, can't attack you or planeswalkers you control, and
//! can't be sacrificed.
//! At the beginning of each opponent's upkeep, you may have that player gain control of equipped
//! creature until end of turn. If you do, untap it.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CANT_ATTACK_YOU: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackYouOrYourPlaneswalkers(Objects::AttachedTo),
    when: When::Never,
};

pub static CARD: CardDef = Printed::AssaultSuit
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::rule_change(&CANT_ATTACK_YOU),
        Ability::rule_change(&ATTACHED_CANT_BE_SACRIFICED),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &sequence(&[
                may(
                    you(),
                    &modify(
                        Objects::AttachedTo,
                        &[Modification::ControlBy(&that_player())],
                        Duration::EndOfTurn,
                    ),
                ),
                if_then(if_you_do(), &Effect::Untap(those())),
            ]),
        ),
        Ability::equip(mana("{3}")),
    ])
    .card();
