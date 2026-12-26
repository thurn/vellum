//! A mana ability that does something more than add its mana, as "{T}: Add {C}{C}. This land
//! deals 2 damage to you." says.

use super::{Ability, AbilityKind, Behavior};
use crate::cost::Cost;
use crate::effect::{Amount, Effect, Players};
use crate::mana::{Kinds, Term};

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
    /// A const fn cannot make a reference to a sequence it builds from an argument, so the card
    /// writes the whole body, and the builder checks its first instruction.
    ///
    /// # Panics
    ///
    /// As the definition compiles, if `body` is not such a sequence of at least two
    /// instructions.
    pub const fn mana_then(cost: Cost, body: &'static Effect) -> Ability {
        let Effect::Sequence(effects) = body else {
            panic!("a mana ability that does more is a sequence");
        };
        let [
            Effect::AddMana {
                player: Players::You,
                mana,
            },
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

    /// [`Ability::mana_then`] of a product that no one [`ManaSet`](crate::ManaSet) says: "Add
    /// {W}{U}{B}{R}{G}. When you next cast a spell this turn, ...". `terms` is as
    /// [`Ability::mana_of`] takes it, each a fixed number of one kind of mana, so that nothing is
    /// asked between the mana and the instructions after it. `body` is a
    /// [`sequence`](crate::effect::build::sequence) that starts with [`Effect::AddProduct`] for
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
                Effect::AddProduct {
                    player: Players::You,
                },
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
                    Effect::AddMana { .. } | Effect::AddProduct { .. },
                    rest @ ..,
                ],
            )) => rest,
            Behavior::Data(_) | Behavior::Custom(_) => &[],
        }
    }
}
