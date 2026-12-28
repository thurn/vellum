// Generated from the card store by `just card header`: notes go below the end marker.
//! Part in Friendship {4}{G}
//! Enchantment
//!
//! Whenever a nontoken creature you control dies, reveal cards from the top of your library until
//! you reveal a creature card. If its mana value is less than or equal to the number of lands you
//! control, put it onto the battlefield. Otherwise, put it into your hand. Put the rest on the
//! bottom of your library in a random order. This ability triggers only once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const LANDS: Objects = permanents(Filter::All(&[land(), yours()]));

static CHEAP: Filter = Filter::stat(
    Stat::ManaValue,
    Comparison::AtMost,
    StatValue::Amount(&Amount::Count(&LANDS)),
);

pub static CARD: CardDef = Printed::PartInFriendship
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Dies,
        Subject::A(Filter::All(&[
            Filter::Not(&Filter::Token),
            creature(),
            yours(),
        ])),
    ))
    .triggers_once_each_turn()
    .effect(&reveal_until_then(
        you(),
        creature(),
        &Revealed::new(
            PutTo::BattlefieldIfElseHand(&CHEAP),
            LibraryRest::Bottom(LibraryOrder::Random),
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a creature card that costs more than your lands goes to your hand")
                .battlefield(P0, &[Card::PartInFriendship, Prop::Vanilla, Card::Forest])
                .battlefield(P1, &[Prop::GreenCreature, Card::Island, Card::Island])
                .library(P0, &[Card::Plains, Prop::GreenCreature, Card::Island])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                    advance_to(1, TurnStep::PostcombatMain),
                    ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                    ME.has(Zone::Hand, Prop::GreenCreature, 1),
                    ME.has_cards(Zone::Library, 2),
                ]),
        ];
}
