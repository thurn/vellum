// Generated from the card store by `just card header`: notes go below the end marker.
//! Rowan Kenrith {4}{R}{R}
//! Legendary Planeswalker — Rowan, loyalty 4
//!
//! +2: During target player's next turn, each creature that player controls attacks if able.
//! −2: Rowan Kenrith deals 3 damage to each tapped creature target player controls.
//! −8: Target player gets an emblem with "Whenever you activate an ability that isn't a mana
//! ability, copy it. You may choose new targets for the copy."
//! Partner with Will Kenrith
//! Rowan Kenrith can be your commander.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "During target player's next turn, each creature that player controls attacks if able."
static THEY_ATTACK: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::MustAttack(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ]))),
    when: When::AsUsual,
};

pub static EMBLEM: CardDef = card(
    "Rowan Kenrith Emblem",
    &[
        Face::EMPTY.abilities(&[Ability::triggered(&Trigger::activates(Players::You))
            .effect(&copy_spell(Objects::TriggeredOn))]),
    ],
);

pub static CARD: CardDef = Printed::RowanKenrith
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::player())
            .effect(&change_rule(&THEY_ATTACK, Duration::DuringTheirNextTurn)),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::player())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(permanents_controlled_by(
                    &target_player(),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
                )),
                amount: Amount::Fixed(3),
            }),
        Ability::activated(Cost::loyalty(-8))
            .target(&TargetSpec::player())
            .effect(&get_emblem(target_player(), &EMBLEM)),
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Will Kenrith")),
        partner_with_trigger(&may(target_player(), &partner_with_search("Will Kenrith"))),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
