//! A mana ability that does something more than add its mana, as "{T}: Add {C}{C}. This land
//! deals 2 damage to you." says, and one whose mana goes to a player its controller chooses.

use super::{Ability, AbilityKind, Behavior};
use crate::ChosenKind;
use crate::DamageInstruction;
use crate::ManaGain;
use crate::continuous::Modification;
use crate::cost::Cost;
use crate::effect::{Amount, Effect, OneColorTerms, Players};
use crate::mana::{Kinds, ManaSet, Term};

/// The builder and reader of a mana ability's instructions after its mana.
impl Ability {
    /// A mana ability whose effect adds mana and then does more
    /// ([CR 605.1a](https://yawgatog.com/resources/magic-rules/#R6051a)): an activated ability
    /// that "could add mana to a player's mana pool when it resolves" is a mana ability whatever
    /// else it does. `body` is a [`sequence`](crate::effect::build::sequence) whose first
    /// instruction adds the ability's mana for its controller
    /// ([`add_mana`](crate::effect::build::add_mana) with [`you`](crate::effect::build::you)),
    /// which is what the ability is known to produce ([`Ability::produces`]); the rest happen as
    /// the ability resolves. Ancient Tomb's is `sequence(&[add_mana(you(), {C}{C}),
    /// deal_damage_to(you(), 2)])`, as are the pain lands' and Tarnished Citadel's.
    ///
    /// Or `body` is an [`Effect::UnlessAny`] around the instruction that adds the mana: "Choose a
    /// color. Add one mana of that color unless any player pays {1}." ([`Ability::mana_unless`]).
    ///
    /// A const fn cannot make a reference to a sequence it builds from an argument, so the card
    /// writes the whole body, and the builder checks its first instruction.
    ///
    /// # Panics
    ///
    /// As the definition compiles, if `body` is neither such a sequence of at least two
    /// instructions nor such an unless.
    pub const fn mana_then(cost: Cost, body: &'static Effect) -> Ability {
        if let Effect::UnlessAny {
            effect:
                Effect::Mana(ManaGain::Choice {
                    player: Players::You,
                    mana,
                }),
            ..
        } = body
        {
            return Ability {
                body: Behavior::Data(body),
                ..Ability::mana(cost, *mana)
            };
        }
        let Effect::Sequence(effects) = body else {
            panic!("a mana ability that does more is a sequence");
        };
        let [
            Effect::Mana(ManaGain::Choice {
                player: Players::You,
                mana,
            }),
            rest @ ..,
        ] = effects
        else {
            panic!("its first instruction adds the ability's mana for its controller");
        };
        assert!(
            !rest.is_empty(),
            "a mana ability that does nothing more is `Ability::mana`"
        );
        Ability {
            body: Behavior::Data(body),
            ..Ability::mana(cost, *mana)
        }
    }

    /// Of a mana ability that adds its mana unless a player pays ([`Ability::mana_then`] of an
    /// [`Effect::UnlessAny`]), the mana, the players asked and the cost each is offered: "Add one
    /// mana of that color unless any player pays {1}." The player who activates it chooses the
    /// color first. Then each player in turn order is asked, and once one pays, the ability makes
    /// no mana ([CR 118.12a]). No payment can count on its mana, so it must be activated only at
    /// instant speed ([`Ability::as_an_instant`]), which the card table checks. Rhystic Cave.
    ///
    /// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
    #[inline]
    pub const fn mana_unless(&self) -> Option<(ManaSet, Players, Cost)> {
        if !matches!(self.kind, AbilityKind::Mana) {
            return None;
        }
        match self.body {
            Behavior::Data(Effect::UnlessAny {
                effect:
                    Effect::Mana(ManaGain::Choice {
                        player: Players::You,
                        mana,
                    }),
                players,
                cost,
            }) => Some((*mana, *players, *cost)),
            Behavior::Data(_) | Behavior::Custom(_) => None,
        }
    }

    /// [`Ability::mana_then`] of a product that no one [`ManaSet`](crate::ManaSet) says: "Add
    /// {W}{U}{B}{R}{G}. When you next cast a spell this turn, ...". `terms` is as
    /// [`Ability::mana_of`] takes it, each a fixed number of one kind of mana, so that nothing is
    /// asked between the mana and the instructions after it. `body` is a
    /// [`sequence`](crate::effect::build::sequence) that starts with [`crate::ManaGain::Product`] for
    /// [`you`](crate::effect::build::you). Codie, Vociferous Codex.
    ///
    /// # Panics
    ///
    /// As the definition compiles, if `terms` or `body` is anything else.
    pub const fn mana_of_then(
        cost: Cost,
        terms: &'static [Term],
        body: &'static Effect,
    ) -> Ability {
        let Effect::Sequence(
            [
                Effect::Mana(ManaGain::Product {
                    player: Players::You,
                }),
                _,
                ..,
            ],
        ) = body
        else {
            panic!("a sequence that adds the ability's product for its controller, then does more");
        };
        let mut i = 0;
        while i < terms.len() {
            assert!(
                matches!(terms[i].kinds, Kinds::Fixed(bits) if bits.is_power_of_two())
                    && matches!(terms[i].amount, Amount::Fixed(_)),
                "each term is a fixed number of one kind of mana"
            );
            i += 1;
        }
        Ability {
            body: Behavior::Data(body),
            ..Ability::mana_of(cost, terms)
        }
    }

    /// "[Cost]: Choose a player. That player adds [mana]." It is a mana ability though the mana may
    /// go to another player ([CR 605.1a]): "it could add mana to a player’s mana pool when it
    /// resolves". It has no target. The player is chosen as it resolves, which is at once
    /// ([CR 605.3b]): "it resolves immediately after it is activated."
    ///
    /// `produces` is the mana, of one kind, and `effect` the whole of what the ability does:
    /// [`choose_value`](crate::effect::build::choose_value) of a player by
    /// [`you`](crate::effect::build::you), then [`crate::ManaGain::OfKind`] of the same mana for
    /// [`Players::Chosen`]. A const fn cannot make a reference to a sequence it builds from an
    /// argument, so the card writes both. No payment activates it unless its player says so.
    /// Valleymaker.
    ///
    /// # Panics
    ///
    /// As the definition compiles, if `effect` is anything else.
    ///
    /// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
    /// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
    pub const fn mana_for_chosen_player(
        cost: Cost,
        produces: ManaSet,
        effect: &'static Effect,
    ) -> Ability {
        let ability = Ability {
            body: Behavior::Data(effect),
            ..Ability::mana(cost, produces)
        };
        assert!(
            ability.is_for_chosen_player(),
            "it chooses a player, who then adds a fixed amount of one kind of mana"
        );
        let Effect::Sequence([_, Effect::Mana(ManaGain::OfKind { kind, amount, .. })]) = effect
        else {
            panic!("it chooses a player, who then adds the mana");
        };
        assert!(
            produces.colors == 1 << *kind as u8
                && matches!(amount, Amount::Fixed(n) if *n == produces.amount),
            "the ability produces the mana that its effect adds"
        );
        ability
    }

    /// "[Cost]: Choose a player. That player adds one mana of any color they choose.", as
    /// Spectral Searchlight does. It is a mana ability ([CR 605.1a]), so it doesn't use the
    /// stack. No payment activates it unless its player says so ([CR 605.3a]): "A player may
    /// activate an activated mana ability whenever they have priority, whenever they are casting
    /// a spell or activating an ability that requires a mana payment, or whenever a rule or
    /// effect asks for a mana payment". `cost` is {T}, which takes no choice.
    ///
    /// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
    /// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
    pub const fn mana_of_any_color_for_chosen_player(cost: Cost) -> Ability {
        static BODY: Effect = Effect::Sequence(&[
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Player,
                among: None,
            },
            Effect::Mana(ManaGain::OfOneColor {
                player: Players::Chosen,
                amount: Amount::Fixed(1),
                terms: OneColorTerms::PLAIN,
            }),
        ]);
        Ability {
            body: Behavior::Data(&BODY),
            ..Ability::mana(cost, ManaSet::any_color(1))
        }
    }

    /// A mana ability whose `body` runs when it resolves, without using the stack ([CR 605.1a],
    /// [CR 605.3b]). Used when the mana depends on a counter or choice added by the effect itself.
    ///
    /// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
    /// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
    pub const fn mana_effect(cost: Cost, produces: ManaSet, body: &'static Effect) -> Ability {
        Ability {
            body: Behavior::Data(body),
            ..Ability::mana(cost, produces)
        }
    }

    /// Whether this is a mana ability whose full effect body runs on resolution rather than
    /// through the fixed-term product path ([`Ability::mana_effect`]).
    #[inline]
    pub const fn is_effect_mana(&self) -> bool {
        matches!(self.kind, AbilityKind::Mana)
            && !self.is_for_chosen_player()
            && self.mana_unless().is_none()
            && match self.body {
                Behavior::Data(effect) => !matches!(
                    effect,
                    Effect::Mana(ManaGain::Choice { .. } | ManaGain::Product { .. })
                        | Effect::Sequence([
                            Effect::Mana(ManaGain::Choice { .. } | ManaGain::Product { .. }),
                            ..
                        ])
                ),
                Behavior::Custom(_) => false,
            }
    }

    /// Whether this is a mana ability whose mana goes to a player its controller chooses
    /// ([`Ability::mana_for_chosen_player`],
    /// [`Ability::mana_of_any_color_for_chosen_player`]).
    #[inline]
    pub const fn is_for_chosen_player(&self) -> bool {
        matches!(self.kind, AbilityKind::Mana)
            && matches!(
                self.body,
                Behavior::Data(Effect::Sequence([
                    Effect::ChooseValue {
                        player: Players::You,
                        kind: ChosenKind::Player,
                        among: None,
                    },
                    Effect::Mana(
                        ManaGain::OfKind {
                            player: Players::Chosen,
                            amount: Amount::Fixed(_),
                            spent_only: None,
                            ..
                        } | ManaGain::OfOneColor {
                            player: Players::Chosen,
                            amount: Amount::Fixed(_),
                            ..
                        }
                    ),
                ]))
            )
    }

    /// Of a mana ability [`Ability::mana_then`] or [`Ability::mana_of_then`] makes, the instructions after its mana, which
    /// the mana solver counts as the price of tapping its source. Empty for any other ability.
    #[inline]
    pub const fn after_mana(&self) -> &'static [Effect] {
        if !matches!(self.kind, AbilityKind::Mana) {
            return &[];
        }
        match self.body {
            Behavior::Data(Effect::Sequence(
                [
                    Effect::Mana(ManaGain::Choice { .. } | ManaGain::Product { .. }),
                    rest @ ..,
                ],
            )) => rest,
            Behavior::Data(_) | Behavior::Custom(_) => &[],
        }
    }

    /// Whether an instruction after the mana gives an object the mana's color
    /// ([`Modification::ColorOfManaProduced`]), so the player names the color of mana that leaves it
    /// to them before that instruction rather than after it.
    pub const fn reads_color_of_mana(&self) -> bool {
        let rest = self.after_mana();
        let mut i = 0;
        while i < rest.len() {
            if let Effect::Modify { modifications, .. } = &rest[i] {
                let mut j = 0;
                while j < modifications.len() {
                    if matches!(modifications[j], Modification::ColorOfManaProduced) {
                        return true;
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        false
    }

    /// Of a triggered mana ability ([`Ability::mana_change`]), the instruction it carries out after
    /// it adds its mana, in the same resolution: "Whenever a player taps a land for mana, [...] that
    /// player adds one mana of any type that land produced. Then that land deals 1 damage to that
    /// player." In it, [`crate::Objects::TriggeredOn`] is the permanent tapped for mana and
    /// [`Players::ThatPlayer`] the player who tapped it. The ability resolves without the stack
    /// ([CR 605.4a]): "A triggered mana ability doesn't go on the stack, so it can't be targeted,
    /// countered, or otherwise responded to. Rather, it resolves immediately after the mana ability
    /// that triggered it, without waiting for priority." `None` for any other ability.
    ///
    /// [CR 605.4a]: https://yawgatog.com/resources/magic-rules/#R6054a
    #[inline]
    pub const fn after_added_mana(&self) -> Option<&'static Effect> {
        match self.body {
            Behavior::Data(Effect::Sequence([])) | Behavior::Custom(_) => None,
            Behavior::Data(effect) => {
                if matches!(self.kind, AbilityKind::ManaChange) {
                    Some(effect)
                } else {
                    None
                }
            }
        }
    }

    /// The life that [`Ability::after_added_mana`] takes from the player who tapped the permanent:
    /// the damage it says the permanent deals them, unless it is prevented. The mana solver counts
    /// it as the price of the tap.
    pub const fn damage_after_added_mana(&self) -> u8 {
        if let Some(Effect::Damage(DamageInstruction::DealDamageFrom {
            from: crate::Objects::TriggeredOn,
            to: crate::Recipients::Players(Players::ThatPlayer),
            amount: Amount::Fixed(n),
        })) = self.after_added_mana()
        {
            *n
        } else {
            0
        }
    }

    /// Whether it has an effect to carry out ([`Ability::effect`]): it resolves, it replaces an
    /// event with its effect, it does more after it adds mana to a tap
    /// ([`Ability::after_added_mana`]), or it acts from an opening hand.
    pub(super) const fn carries_effect(&self) -> bool {
        self.resolves()
            || matches!(
                self.kind,
                AbilityKind::Replacement | AbilityKind::ManaChange
            )
            || self.acts_from_opening_hand()
    }
}
