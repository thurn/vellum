// Generated from the card store by `just card header`: notes go below the end marker.
//! Owlbear Cub {2}{G}
//! Creature — Bird Bear, 3/3
//!
//! Mama's Coming — Whenever this creature attacks a player who controls eight or more lands, look
//! at the top eight cards of your library. You may put a creature card from among them onto the
//! battlefield tapped and attacking that player. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EIGHT: Objects = top_of_library(&Players::You, 8);

/// "A player who controls eight or more lands", asked of the player attacked.
const EIGHT_LANDS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::DefendingPlayer),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::OwlbearCub
    .abilities(&[Trigger::ATTACKS
        .attacking(Players::EachOpponent)
        .while_(&EIGHT_LANDS)
        .effect(&sequence(&[
            look_at(you(), EIGHT),
            may_choose(
                you(),
                matching(&EIGHT, creature()),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                attacking: Some(Attacking::ThatPlayer),
                ..onto_battlefield(those())
            }),
            put_into_library(Objects::LookedAt, LibraryPosition::BottomRandom),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Mama's Coming")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CUB: &str = Card::OwlbearCub;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature enters tapped and attacking a player with eight lands")
            .battlefield(P0, &[CUB])
            .battlefield(P1, &[Card::Island; 8])
            .library(P0, &[Prop::Vanilla, Card::Swamp])
            .actions(&[
                ME.attacks_with(CUB),
                stack(1),
                Resolve,
                ME.yes(),
                ME.controls(Prop::Vanilla, 1),
                ME.tapped(Prop::Vanilla, 1),
                ME.has_cards(Zone::Library, 1),
            ]),
        Scenario::new("a player with seven lands does not wake the Cub")
            .battlefield(P0, &[CUB])
            .battlefield(P1, &[Card::Island; 7])
            .library(P0, &[Prop::Vanilla, Card::Swamp])
            .actions(&[
                ME.attacks_with(CUB),
                stack(0),
                ME.library_top(&[Prop::Vanilla, Card::Swamp]),
            ]),
        Scenario::new("only the attacked player's lands count and the creature attacks them")
            .seats(3)
            .battlefield(P0, &[CUB])
            .battlefield(P1, &[Card::Island; 2])
            .battlefield(P2, &[Card::Island; 8])
            .library(P0, &[Prop::Vanilla, Card::Swamp])
            .actions(&[
                ME.attacks_with(CUB),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
                stack(1),
                Resolve,
                ME.yes(),
                ME.tapped(Prop::Vanilla, 1),
                advance_to(1, TurnStep::PostcombatMain),
                Player(P2).life(15),
                THEM.life(20),
            ]),
    ];
}
