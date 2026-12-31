// Generated from the card store by `just card header`: notes go below the end marker.
//! Keeper of the Beasts {G}{G}
//! Creature — Human Wizard, 1/2
//!
//! {G}, {T}: Choose target opponent who controls more creatures than you do as you activate this
//! ability. Create a 2/2 green Beast creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Keeper of the Beasts
static BEAST: CardDef = Token::BeastTokenG22.card();

/// "Who controls more creatures than you do".
const MORE_CREATURES: Condition = Condition::Compare(
    Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, creature())),
    Comparison::MoreThan,
    Amount::Count(&permanents_controlled_by(&Players::You, creature())),
);

pub static CARD: CardDef = Printed::KeeperOfTheBeasts
    .abilities(
        &[Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::opponent().only_as_chosen(&MORE_CREATURES))
            .effect(&create_tokens(you(), &BEAST, 1))],
    )
    .card()
    .creating(&[&BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KEEPER: &str = Card::KeeperOfTheBeasts;
    const ELK: &str = Prop::Vanilla;
    const BEARS: &str = Prop::GreenCreature;
    const BEAST: &str = Token::BeastTokenG22.name;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Keeper makes a Beast while an opponent has more creatures")
            .battlefield(P0, &[KEEPER, Card::Forest])
            .battlefield(P1, &[ELK, BEARS])
            .actions(&[ME.activates(KEEPER, 0), Resolve, ME.controls(BEAST, 1)]),
        Scenario::new("An opponent with fewer creatures is not a target")
            .battlefield(P0, &[KEEPER, Card::Forest])
            // A land to play, so that the player is asked for something.
            .hand(P0, &[Card::Forest])
            .actions(&[ME.can_activate(KEEPER, false)]),
        Scenario::new("Only an opponent with more creatures can be chosen among three players")
            .seats(3)
            .battlefield(P0, &[KEEPER, Card::Forest])
            .battlefield(P1, &[ELK])
            .battlefield(P2, &[ELK, BEARS])
            .actions(&[ME.activates(KEEPER, 0), Resolve, ME.controls(BEAST, 1)]),
    ];
}
