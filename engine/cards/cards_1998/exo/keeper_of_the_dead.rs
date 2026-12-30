// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of the Dead {B}{B}
//! Creature — Human Wizard, 1/2
//!
//! {B}, {T}: Choose target opponent who has at least two fewer creature cards in their graveyard
//! than you do as you activate this ability. Destroy target nonblack creature that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "At least two fewer creature cards in their graveyard than you do".
const TWO_FEWER: Condition = Condition::Compare(
    Amount::Plus(
        2,
        &Amount::Count(&cards_in(Zone::Graveyard, &Players::ThatPlayer, creature())),
    ),
    Comparison::AtMost,
    Amount::Count(&cards_in(Zone::Graveyard, &Players::You, creature())),
);

pub static CARD: CardDef = Printed::KeeperOfTheDead
    .abilities(
        &[Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .targeting(&[
                TargetSpec::opponent().only_as_chosen(&TWO_FEWER),
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]))
                .controlled_by_target(0),
            ])
            .effect(&destroy(nth_target(1)))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KEEPER: &str = Card::KeeperOfTheDead;
    const ELK: &str = Prop::Vanilla;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Keeper destroys a creature of an opponent with two fewer creature cards")
            .battlefield(P0, &[KEEPER, Card::Swamp])
            .graveyard(P0, &[ELK, BEARS])
            .battlefield(P1, &[ELK])
            .actions(&[
                ME.activates(KEEPER, 0),
                Resolve,
                THEM.has(Zone::Graveyard, ELK, 1),
            ]),
        Scenario::new("An opponent with only one fewer creature card is not a target")
            .battlefield(P0, &[KEEPER, Card::Swamp])
            .graveyard(P0, &[ELK, BEARS])
            .graveyard(P1, &[ELK])
            .battlefield(P1, &[ELK])
            // A land to play, so that the player is asked for something.
            .hand(P0, &[Card::Swamp])
            .actions(&[ME.can_activate(KEEPER, false)]),
        Scenario::new("The graveyards are not compared again as the ability resolves")
            .interaction(&[Card::TormodsCrypt])
            .battlefield(P0, &[KEEPER, Card::Swamp])
            .graveyard(P0, &[ELK, BEARS])
            .battlefield(P1, &[ELK, Card::TormodsCrypt])
            .actions(&[
                ME.activates(KEEPER, 0),
                THEM.activates(Card::TormodsCrypt, 0),
                THEM.targets_player(Player(P0)),
                Resolve,
                ME.has(Zone::Graveyard, ELK, 0),
                THEM.has(Zone::Graveyard, ELK, 1),
            ]),
        Scenario::new("Only an opponent far enough behind can be chosen among three players")
            .seats(3)
            .battlefield(P0, &[KEEPER, Card::Swamp])
            .graveyard(P0, &[ELK, BEARS])
            .graveyard(P1, &[ELK])
            .battlefield(P1, &[ELK])
            .battlefield(P2, &[BEARS])
            .actions(&[
                ME.activates(KEEPER, 0),
                Resolve,
                Player(P2).has(Zone::Graveyard, BEARS, 1),
                THEM.controls(ELK, 1),
            ]),
        Scenario::new("Either of two opponents far enough behind can be chosen")
            .seats(3)
            .battlefield(P0, &[KEEPER, Card::Swamp])
            .graveyard(P0, &[ELK, BEARS])
            .battlefield(P1, &[ELK])
            .battlefield(P2, &[BEARS])
            .actions(&[
                ME.activates(KEEPER, 0),
                ME.targets_player(Player(P2)),
                Resolve,
                Player(P2).has(Zone::Graveyard, BEARS, 1),
                THEM.controls(ELK, 1),
            ]),
    ];
}
