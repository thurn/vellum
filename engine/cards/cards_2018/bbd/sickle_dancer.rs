// Generated from the card store by `just card header`: notes go below the end marker.
//! Sickle Dancer {2}{B}
//! Creature — Human Warrior, 3/2
//!
//! Whenever this creature attacks, if your team controls another Warrior, this creature gets +1/+1
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OTHER_WARRIOR: Objects = Objects::Other(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Subtype(Subtype::Warrior), your_teams()]),
});

// The condition is an intervening "if": it is checked as the creature attacks and again as the
// ability resolves.
pub static CARD: CardDef = Printed::SickleDancer
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&exists(&OTHER_WARRIOR))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAMPION: &str = Card::SickleDancer;
    const WARRIOR: &str = Card::ElvishWarrior;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sickle Dancer stays 3/2 if the other Warrior leaves first")
                .battlefield(P0, &[CHAMPION, WARRIOR])
                .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
                .hand(P1, &[Prop::Removal])
                .actions(&[
                    THEM.passes(),
                    THEM.passes(),
                    ME.attacks_with(CHAMPION),
                    ME.done_attacking(),
                    stack(1),
                    THEM.casts(Prop::Removal),
                    THEM.targets(WARRIOR),
                    Resolve,
                    ME.controls(WARRIOR, 0),
                    ME.pt(CHAMPION, 3, 2),
                ]),
        ];
}
