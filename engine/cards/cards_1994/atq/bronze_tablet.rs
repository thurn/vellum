// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronze Tablet {6}
//! Artifact
//!
//! Remove this card from your deck before playing if you're not playing for ante.
//! This artifact enters tapped.
//! {4}, {T}: Exile this artifact and target nontoken permanent an opponent owns. That player may
//! pay 10 life. If they do, put this card into its owner's graveyard. Otherwise, that player owns
//! this card and you own the other exiled card.
// End of the generated card header.

use crate::prelude::*;

/// "This card": the Tablet that this resolution exiled. One that had left the battlefield before
/// is not exiled, so nothing more happens to it.
const THIS_CARD: Objects = matching(
    &Objects::ExiledThisWay,
    Filter::OneOf(&Objects::ThisIn(Zone::Exile)),
);

/// "The other exiled card". There is none if the Tablet, which an opponent may own, was the target.
const OTHER_CARD: Objects = matching(
    &Objects::ExiledThisWay,
    Filter::Not(&Filter::OneOf(&Objects::ThisIn(Zone::Exile))),
);

/// "That player": the owner of the target, whoever controlled it.
const THAT_PLAYER: Players = owner_of(target());

pub static CARD: CardDef = Printed::BronzeTablet
    .abilities(&[
        Ability::ONLY_FOR_ANTE,
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Not(&Filter::Token),
                Filter::Owned(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                exile(Objects::And(&Objects::This, &target())),
                may_pay_cost(THAT_PLAYER, Cost::of_parts(&[CostPart::Life(10)])),
                if_else(
                    if_you_do(),
                    &Effect::PutIntoGraveyard(THIS_CARD),
                    &sequence(&[
                        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::BecomeOwner {
                            player: THAT_PLAYER,
                            cards: THIS_CARD,
                        })),
                        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::BecomeOwner {
                            player: Players::You,
                            cards: OTHER_CARD,
                        })),
                    ]),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TABLET: &str = Card::BronzeTablet;
    const BEAR: &str = Prop::GreenCreature;
    /// The Tablet's ability, after the line about ante and "enters tapped".
    const TRADE: u8 = 2;

    /// Casts Cloudpiercer for its mutate cost.
    const MUTATE: Action = Action::Cast {
        player: P0,
        card: Card::Cloudpiercer,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    /// A player with the Tablet and the mana for it, against a player with a creature.
    const TRADES: Scenario = Scenario::setup()
        .for_ante()
        .battlefield(
            P0,
            &[
                TABLET,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .battlefield(P1, &[BEAR]);

    /// A player who takes an opponent's Tablet, with the mana to use it.
    const STOLEN: Scenario = Scenario::setup()
        .for_ante()
        .permanents(P0, &[Permanent::new(Card::Island); 8])
        .hand(P0, &[Card::StealArtifact])
        .battlefield(P1, &[TABLET, BEAR])
        .interaction(&[Card::StealArtifact]);

    pub const SCENARIOS: &[Scenario] = &[
        TRADES
            .titled("The owner doesn't pay 10 life, and the exiled cards trade owners")
            .actions(&[
                ME.activates(TABLET, TRADE),
                Resolve,
                THEM.no(),
                ME.has(Zone::Exile, BEAR, 1),
                ME.has_cards(Zone::Exile, 1),
                THEM.has(Zone::Exile, TABLET, 1),
                THEM.has_cards(Zone::Exile, 1),
                THEM.life(20),
            ]),
        TRADES
            .titled("The owner pays 10 life, and the Tablet goes to its owner's graveyard")
            .actions(&[
                ME.activates(TABLET, TRADE),
                Resolve,
                THEM.yes(),
                THEM.life(10),
                ME.has(Zone::Graveyard, TABLET, 1),
                THEM.has(Zone::Exile, BEAR, 1),
                ME.has_cards(Zone::Exile, 0),
            ]),
        TRADES
            .titled("A player with less than 10 life can't pay and is not asked")
            .life(P1, 9)
            .actions(&[
                ME.activates(TABLET, TRADE),
                Resolve,
                ME.has(Zone::Exile, BEAR, 1),
                THEM.has(Zone::Exile, TABLET, 1),
                THEM.life(9),
            ]),
        Scenario::new("With its target gone the Tablet stays on the battlefield, tapped")
            .for_ante()
            .battlefield(P0, &[TABLET])
            .permanents(P0, &[Permanent::new(Card::Island); 7])
            .hand(P0, &[Prop::Removal])
            .battlefield(P1, &[BEAR])
            .actions(&[
                ME.activates(TABLET, TRADE),
                ME.casts(Prop::Removal),
                Resolve,
                THEM.has(Zone::Hand, BEAR, 1),
                Resolve,
                ME.controls(TABLET, 1),
                ME.tapped(TABLET, 1),
                ME.has_cards(Zone::Exile, 0),
                THEM.life(20),
            ]),
        TRADES
            .titled("A Tablet that has left is not exiled, and you still become the owner")
            .battlefield(P1, &[BEAR, Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.activates(TABLET, TRADE),
                ME.targets(BEAR),
                THEM.casts(Prop::Removal),
                Resolve,
                Resolve,
                THEM.no(),
                ME.has(Zone::Hand, TABLET, 1),
                ME.has(Zone::Exile, BEAR, 1),
                THEM.has_cards(Zone::Exile, 0),
            ]),
        TRADES
            .titled("The owner may pay for a Tablet that has left, and keeps their exiled card")
            .battlefield(P1, &[BEAR, Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.activates(TABLET, TRADE),
                ME.targets(BEAR),
                THEM.casts(Prop::Removal),
                Resolve,
                Resolve,
                THEM.yes(),
                THEM.life(10),
                ME.has(Zone::Hand, TABLET, 1),
                THEM.has(Zone::Exile, BEAR, 1),
            ]),
        // The Tablet that Scour from Existence exiled is not a card this ability exiled.
        TRADES
            .titled("A Tablet that something else exiled keeps its owner")
            .battlefield(
                P1,
                &[
                    BEAR,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P1, &[Card::ScourFromExistence])
            .interaction(&[Card::ScourFromExistence])
            .actions(&[
                ME.activates(TABLET, TRADE),
                ME.targets(BEAR),
                THEM.casts(Card::ScourFromExistence),
                THEM.targets(TABLET),
                Resolve,
                Resolve,
                THEM.no(),
                ME.has(Zone::Exile, TABLET, 1),
                ME.has(Zone::Exile, BEAR, 1),
                THEM.has_cards(Zone::Exile, 0),
            ]),
        // "If using a copy of the Tablet, you must trade the copy card".
        Scenario::new("A copy of the Tablet trades the card that is the copy")
            .for_ante()
            .permanents(P0, &[Permanent::new(Card::Island); 4])
            .hand(P0, &[Card::SculptingSteel])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .battlefield(P1, &[TABLET])
            .interaction(&[Card::SculptingSteel])
            .actions(&[
                ME.casts(Card::SculptingSteel),
                Resolve,
                ME.picks_up_to(TABLET),
                ME.controls(TABLET, 1),
                ME.tapped(TABLET, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(TABLET, TRADE),
                Resolve,
                THEM.no(),
                THEM.has(Zone::Exile, Card::SculptingSteel, 1),
                ME.has(Zone::Exile, TABLET, 1),
                THEM.has_cards(Zone::Exile, 1),
            ]),
        // "You only have to give them back their Tablet."
        STOLEN
            .titled("With an opponent's Tablet you give back only the Tablet")
            .actions(&[
                ME.casts(Card::StealArtifact),
                Resolve,
                ME.activates(TABLET, TRADE),
                ME.targets(BEAR),
                Resolve,
                THEM.no(),
                THEM.has(Zone::Exile, TABLET, 1),
                THEM.has_cards(Zone::Exile, 1),
                ME.has(Zone::Exile, BEAR, 1),
                ME.has_cards(Zone::Exile, 1),
            ]),
        STOLEN
            .titled("An opponent's Tablet that targets itself stays theirs")
            .actions(&[
                ME.casts(Card::StealArtifact),
                Resolve,
                ME.activates(TABLET, TRADE),
                ME.targets(TABLET),
                Resolve,
                THEM.no(),
                THEM.has(Zone::Exile, TABLET, 1),
                ME.has_cards(Zone::Exile, 0),
                THEM.controls(BEAR, 1),
            ]),
        // A merged permanent is exiled as all of its cards, and each of them is "this card".
        Scenario::new("Every card of a Tablet that something mutated onto is given away")
            .for_ante()
            .battlefield(P0, &[TABLET])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Mountain),
                    Permanent::new(Card::Mountain),
                    Permanent::new(Card::Mountain),
                    Permanent::new(Card::Mountain),
                ],
            )
            .hand(P0, &[Card::SkilledAnimator, Card::Cloudpiercer])
            .battlefield(P1, &[BEAR])
            .interaction(&[Card::SkilledAnimator, Card::Cloudpiercer])
            .actions(&[
                ME.casts(Card::SkilledAnimator),
                Resolve,
                Resolve,
                MUTATE,
                Resolve,
                ME.no(),
                ME.activates(TABLET, TRADE),
                Resolve,
                THEM.no(),
                THEM.has(Zone::Exile, TABLET, 1),
                THEM.has(Zone::Exile, Card::Cloudpiercer, 1),
                ME.has(Zone::Exile, BEAR, 1),
                ME.has_cards(Zone::Exile, 1),
            ]),
        Scenario::new("In a game of three only the owner of the target is asked and trades")
            .seats(3)
            .for_ante()
            .battlefield(
                P0,
                &[
                    TABLET,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[BEAR])
            .actions(&[
                ME.activates(TABLET, TRADE),
                ME.targets(BEAR),
                Resolve,
                Player(P2).no(),
                ME.has(Zone::Exile, BEAR, 1),
                Player(P2).has(Zone::Exile, TABLET, 1),
                THEM.has_cards(Zone::Exile, 0),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
