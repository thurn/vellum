// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempt with Immortality {4}{B}
//! Sorcery
//!
//! Tempting offer — Return a creature card from your graveyard to the battlefield. Each opponent
//! may return a creature card from their graveyard to the battlefield. For each opponent who does,
//! return a creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE_CARDS: Objects = cards_in(Zone::Graveyard, &Players::You, creature());

/// The opponents who have a creature card to return: nobody else can accept the offer (see CR
/// 608.2d).
const OPPONENTS_WHO_CAN: Players =
    Players::Who(&Players::EachOpponent, &exists(&YOUR_CREATURE_CARDS));

/// "Return a creature card from your graveyard to the battlefield."
static RETURN_YOURS: Effect = sequence(&[
    choose(
        you(),
        YOUR_CREATURE_CARDS,
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    return_to_battlefield(those()),
]);

pub static CARD: CardDef = Printed::TemptWithImmortality
    .abilities(&[Ability::spell().effect(&sequence(&[
        RETURN_YOURS,
        offer_each(
            OPPONENTS_WHO_CAN,
            &sequence(&[
                choose(
                    that_player(),
                    cards_in(Zone::Graveyard, &Players::ThatPlayer, creature()),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                return_to_battlefield(those()),
            ]),
            &RETURN_YOURS,
        ),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Tempting offer")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEMPT: &str = Card::TemptWithImmortality;
    const BEARS: &str = Prop::GreenCreature;
    const PLAIN: &str = Prop::Vanilla;
    const THEIRS: &str = Prop::Flier;
    const SWAMPS: [&str; 5] = [Card::Swamp; 5];

    pub const SCENARIOS: &[Scenario] = &[
        // The third player has no creature card and is not asked.
        Scenario::new("an opponent who returns a creature earns another return")
            .seats(3)
            .battlefield(P0, &SWAMPS)
            .hand(P0, &[TEMPT])
            .graveyard(P0, &[BEARS, PLAIN])
            .graveyard(P1, &[THEIRS])
            .actions(&[
                ME.casts(TEMPT),
                Resolve,
                ME.picks(PLAIN),
                THEM.yes(),
                ME.controls(PLAIN, 1),
                ME.controls(BEARS, 1),
                THEM.controls(THEIRS, 1),
            ]),
        Scenario::new("a declined offer returns one creature")
            .battlefield(P0, &SWAMPS)
            .hand(P0, &[TEMPT])
            .graveyard(P0, &[BEARS, PLAIN])
            .graveyard(P1, &[THEIRS])
            .actions(&[
                ME.casts(TEMPT),
                Resolve,
                ME.picks(PLAIN),
                THEM.no(),
                ME.controls(PLAIN, 1),
                ME.controls(BEARS, 0),
                THEM.controls(THEIRS, 0),
            ]),
        // Worms of the Earth keeps lands from entering, so the opponent's land creature stays
        // in their graveyard and they earn nothing for saying yes.
        Scenario::new("an opponent whose creature can't enter earns no return")
            .interaction(&[Card::WormsOfTheEarth])
            .battlefield(P0, &SWAMPS)
            .battlefield(P1, &[Card::WormsOfTheEarth])
            .hand(P0, &[TEMPT])
            .graveyard(P0, &[BEARS, PLAIN])
            .graveyard(P1, &[Card::DryadArbor])
            .actions(&[
                ME.casts(TEMPT),
                Resolve,
                ME.picks(PLAIN),
                THEM.yes(),
                ME.controls(PLAIN, 1),
                ME.controls(BEARS, 0),
                THEM.controls(Card::DryadArbor, 0),
            ]),
    ];
}
