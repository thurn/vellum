// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald's Horn {3}
//! Artifact
//!
//! As this artifact enters, choose a creature type.
//! Creature spells you cast of the chosen type cost {1} less to cast.
//! At the beginning of your upkeep, look at the top card of your library. If it's a creature card
//! of the chosen type, you may reveal it and put it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOSEN_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Chosen(ChosenKind::CreatureType),
]);

pub static CARD: CardDef = Printed::HeraldsHorn
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            CHOSEN_CREATURE,
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            look_at(you(), top_of_library(&Players::You, 1)),
            may_choose(
                you(),
                Objects::Matching(&those(), CHOSEN_CREATURE),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            reveal(those()),
            return_to_hand(those()),
        ])),
    ])
    .card();
