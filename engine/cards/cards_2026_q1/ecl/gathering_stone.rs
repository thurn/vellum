// Generated from the card store by `just card header`: notes go below the end marker.
//! Gathering Stone {4}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! Spells you cast of the chosen type cost {1} less to cast.
//! When this artifact enters and at the beginning of your upkeep, look at the top card of your
//! library. If it's a card of the chosen type, you may reveal it and put it into your hand. If you
//! don't put the card into your hand, you may put it into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LOOK_THEN_TAKE: Effect = sequence(&[
    look_at(you(), top_of_library(&Players::You, 1)),
    may_choose(
        you(),
        Objects::Matching(&those(), Filter::Chosen(ChosenKind::CreatureType)),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Hand, Place::None),
    ),
    reveal(those()),
    return_to_hand(those()),
    if_then(
        Condition::Not(&Condition::Did),
        &may(you(), &put_into_graveyard(top_of_library(&you(), 1))),
    ),
]);

pub static CARD: CardDef = Printed::GatheringStone
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Chosen(ChosenKind::CreatureType),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::ENTERS).effect(&LOOK_THEN_TAKE),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&LOOK_THEN_TAKE)
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
