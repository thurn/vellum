// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempest Efreet {1}{R}{R}{R}
//! Creature — Efreet, 3/3
//!
//! Remove this card from your deck before playing if you're not playing for ante.
//! {T}, Sacrifice this creature: Target opponent may pay 10 life. If that player doesn't, they
//! reveal a card at random from their hand. Exchange ownership of the revealed card and Tempest
//! Efreet. Put the revealed card into your hand and Tempest Efreet from anywhere into that player's
//! graveyard. This change in ownership is permanent.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TempestEfreet
    .abilities(&[
        Ability::ONLY_FOR_ANTE,
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                may_pay_cost(target_player(), Cost::of_parts(&[CostPart::Life(10)])),
                if_then(
                    Condition::Not(&Condition::Did),
                    &sequence(&[
                        choose_at_random(hand_of(&target_player())),
                        reveal(those()),
                        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::ExchangeOwnership {
                            with: those(),
                            to: Zone::Hand,
                        })),
                    ]),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EFREET: &str = Card::TempestEfreet;
    const BEAR: &str = Prop::GreenCreature;
    /// The Efreet's ability, after the line about ante.
    const TRADE: u8 = 1;

    /// A player with the Efreet against a player with one card in hand.
    const TRADES: Scenario = Scenario::setup()
        .for_ante()
        .battlefield(P0, &[EFREET])
        .hand(P1, &[BEAR]);

    /// Casts Cloudpiercer for its mutate cost.
    const MUTATE: Action = Action::Cast {
        player: P0,
        card: Card::Cloudpiercer,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        TRADES
            .titled("The opponent doesn't pay, and the revealed card trades owners with the Efreet")
            .actions(&[
                ME.activates(EFREET, TRADE),
                Resolve,
                THEM.no(),
                THEM.life(20),
                ME.has(Zone::Hand, BEAR, 1),
                ME.has_cards(Zone::Graveyard, 0),
                THEM.has(Zone::Graveyard, EFREET, 1),
                THEM.has(Zone::Hand, BEAR, 0),
            ]),
        TRADES
            .titled("The opponent pays 10 life and keeps their card")
            .actions(&[
                ME.activates(EFREET, TRADE),
                Resolve,
                THEM.yes(),
                THEM.life(10),
                THEM.has(Zone::Hand, BEAR, 1),
                ME.has(Zone::Graveyard, EFREET, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        TRADES
            .titled("An opponent with less than 10 life can't pay and is not asked")
            .life(P1, 9)
            .actions(&[
                ME.activates(EFREET, TRADE),
                Resolve,
                THEM.life(9),
                ME.has(Zone::Hand, BEAR, 1),
                THEM.has(Zone::Graveyard, EFREET, 1),
            ]),
        TRADES
            .titled("With no card in the opponent's hand the Efreet keeps its owner")
            .hand(P1, &[])
            .actions(&[
                ME.activates(EFREET, TRADE),
                Resolve,
                THEM.no(),
                ME.has(Zone::Graveyard, EFREET, 1),
                ME.has_cards(Zone::Hand, 0),
                THEM.has_cards(Zone::Graveyard, 0),
            ]),
        // The Efreet goes from exile to the graveyard it is put into, which exiles it again.
        TRADES
            .titled("An Efreet exiled as it is sacrificed still trades owners")
            .battlefield(P1, &[Card::LeylineOfTheVoid])
            .interaction(&[Card::LeylineOfTheVoid])
            .actions(&[
                ME.activates(EFREET, TRADE),
                ME.has(Zone::Exile, EFREET, 1),
                Resolve,
                THEM.no(),
                ME.has(Zone::Hand, BEAR, 1),
                ME.has_cards(Zone::Exile, 0),
                THEM.has(Zone::Graveyard, EFREET, 1),
            ]),
        // "From anywhere": the shuffle leaves the Efreet somewhere among four cards.
        TRADES
            .titled("An Efreet shuffled into its owner's library is found there")
            .battlefield(P0, &[EFREET, Card::FeldonsCane])
            .library(P0, &[Card::Island, Card::Plains, Card::Swamp])
            .interaction(&[Card::FeldonsCane])
            .actions(&[
                ME.activates(EFREET, TRADE),
                ME.activates(Card::FeldonsCane, 0),
                Resolve,
                ME.has_cards(Zone::Library, 4),
                Resolve,
                THEM.no(),
                ME.has_cards(Zone::Library, 3),
                ME.has(Zone::Library, EFREET, 0),
                ME.has(Zone::Hand, BEAR, 1),
                THEM.has(Zone::Graveyard, EFREET, 1),
            ]),
        // A token is no card, so only one of the two abilities exchanges anything.
        Scenario::new("A token that is a copy of the Efreet trades nothing")
            .for_ante()
            .battlefield(P0, &[EFREET])
            .permanents(P0, &[Permanent::new(Card::Island); 3])
            .hand(P0, &[Card::CacklingCounterpart])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[BEAR; 3])
            .hand(P1, &[BEAR; 2])
            .interaction(&[Card::CacklingCounterpart])
            .actions(&[
                ME.casts(Card::CacklingCounterpart),
                Resolve,
                ME.controls(EFREET, 2),
                ME.passes(),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(EFREET, TRADE),
                Resolve,
                THEM.no(),
                ME.activates(EFREET, TRADE),
                Resolve,
                THEM.no(),
                ME.has(Zone::Hand, BEAR, 1),
                ME.has(Zone::Graveyard, EFREET, 0),
                THEM.has(Zone::Graveyard, EFREET, 1),
            ]),
        // Every card that the merged permanent became is "Tempest Efreet" (CR 731.3c).
        Scenario::new("Every card of an Efreet that something mutated onto is given away")
            .for_ante()
            .battlefield(P0, &[EFREET])
            .permanents(P0, &[Permanent::new(Card::Mountain); 5])
            .hand(P0, &[Card::Cloudpiercer])
            .hand(P1, &[BEAR])
            .interaction(&[Card::Cloudpiercer])
            .actions(&[
                MUTATE,
                Resolve,
                ME.no(),
                ME.activates(EFREET, TRADE),
                Resolve,
                THEM.no(),
                ME.has(Zone::Hand, BEAR, 1),
                ME.has_cards(Zone::Graveyard, 0),
                THEM.has(Zone::Graveyard, EFREET, 1),
                THEM.has(Zone::Graveyard, Card::Cloudpiercer, 1),
            ]),
        Scenario::new("An opponent can't trade a card for an Efreet they own already")
            .for_ante()
            .permanents(P0, &[Permanent::new(Card::Mountain); 3])
            .hand(P0, &[Card::Threaten])
            .battlefield(P1, &[EFREET])
            .hand(P1, &[BEAR])
            .interaction(&[Card::Threaten])
            .actions(&[
                ME.casts(Card::Threaten),
                Resolve,
                ME.activates(EFREET, TRADE),
                Resolve,
                THEM.no(),
                THEM.has(Zone::Hand, BEAR, 1),
                THEM.has(Zone::Graveyard, EFREET, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        // The two owners exchange, and each card goes to its new owner's zone, though the player
        // who activated the ability is neither.
        Scenario::new("A third player's Efreet trades owners with the target's card")
            .seats(3)
            .for_ante()
            .permanents(P0, &[Permanent::new(Card::Mountain); 3])
            .hand(P0, &[Card::Threaten])
            .hand(P1, &[BEAR])
            .battlefield(P2, &[EFREET])
            .interaction(&[Card::Threaten])
            .actions(&[
                ME.casts(Card::Threaten),
                Resolve,
                ME.activates(EFREET, TRADE),
                ME.targets_player(THEM),
                Resolve,
                THEM.no(),
                Player(P2).has(Zone::Hand, BEAR, 1),
                Player(P2).has_cards(Zone::Graveyard, 0),
                THEM.has(Zone::Graveyard, EFREET, 1),
                ME.has(Zone::Hand, BEAR, 0),
            ]),
    ];
}
