// Generated from the card store by `just card header`: notes go below the end marker.
//! Windcrag Siege {1}{R}{W}
//! Enchantment
//!
//! As this enchantment enters, choose Mardu or Jeskai.
//! • Mardu — If a creature attacking causes a triggered ability of a permanent you control to
//! trigger, that ability triggers an additional time.
//! • Jeskai — At the beginning of your upkeep, create a 1/1 red Goblin creature token. It gains
//! lifelink and haste until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static GOBLIN: CardDef = Token::GoblinToken.card();

/// "If a creature attacking causes a triggered ability of a permanent you control to trigger, that
/// ability triggers an additional time."
static ATTACKING_TRIGGERS_AGAIN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::TriggersAgain {
        sources: TriggerSources::Permanents(yours()),
        cause: TriggerCause::CreatureAttacking,
        spells: false,
        another: false,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::WindcragSiege
    .anchors(&["Mardu", "Jeskai"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::rule_change(&ATTACKING_TRIGGERS_AGAIN).anchored(0),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sequence(&[
                create_tokens(you(), &GOBLIN, 1),
                modify(
                    those(),
                    &[Modification::AddKeywords(
                        Keywords::LIFELINK.union(Keywords::HASTE),
                    )],
                    Duration::EndOfTurn,
                ),
            ]))
            .anchored(1),
    ])
    .card()
    .creating(&[&GOBLIN]);
