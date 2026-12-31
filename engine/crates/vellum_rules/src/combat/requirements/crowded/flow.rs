//! The flow of creatures to what they attack that obeys the most requirements, found by adding the path
//! that gains the most until none gains anything.
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

/// An edge that has `room` left for creatures, each of which obeys `gain` requirements by taking it.
struct Edge {
    from: usize,
    to: usize,
    room: u64,
    gain: i64,
}

/// A network from the creatures to what they attack. The edge at an odd place in the list takes back
/// what the one before it carries.
pub(super) struct Flow {
    nodes: usize,
    edges: Vec<Edge>,
}

impl Flow {
    pub(super) const SOURCE: usize = 0;
    pub(super) const SINK: usize = 1;

    pub(super) fn new(nodes: usize) -> Flow {
        Flow {
            nodes,
            edges: Vec::new(),
        }
    }

    pub(super) fn edge(&mut self, from: usize, to: usize, room: u64, gain: i64) {
        self.edges.push(Edge {
            from,
            to,
            room,
            gain,
        });
        self.edges.push(Edge {
            from: to,
            to: from,
            room: 0,
            gain: -gain,
        });
    }

    /// The most that up to `left` creatures gain. Each step sends creatures along the path that gains
    /// the most for each, and no later path gains more, so it stops at the first that gains nothing.
    pub(super) fn most(mut self, mut left: u64) -> i128 {
        let mut total = 0;
        while left > 0 {
            let Some((gain, path)) = self.best_path() else {
                break;
            };
            let carried = (path.iter())
                .map(|&edge| self.edges[edge].room)
                .fold(left, u64::min);
            for &edge in &path {
                self.edges[edge].room -= carried;
                self.edges[edge ^ 1].room += carried;
            }
            left -= carried;
            total += i128::from(gain) * i128::from(carried);
        }
        total
    }

    /// The path from the source to the sink that gains the most for each creature, if one gains
    /// anything. No cycle gains, so a node is reached the best way after as many rounds as there are
    /// nodes at most.
    fn best_path(&self) -> Option<(i64, Vec<usize>)> {
        let mut reached: Vec<Option<(i64, usize)>> = vec![None; self.nodes];
        reached[Self::SOURCE] = Some((0, usize::MAX));
        for _ in 0..self.nodes {
            let mut changed = false;
            for (at, edge) in self
                .edges
                .iter()
                .enumerate()
                .filter(|(_, edge)| edge.room > 0)
            {
                let Some((so_far, _)) = reached[edge.from] else {
                    continue;
                };
                let gain = so_far + edge.gain;
                if reached[edge.to].is_none_or(|(best, _)| gain > best) {
                    reached[edge.to] = Some((gain, at));
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        let (gain, mut edge) = reached[Self::SINK]?;
        if gain <= 0 {
            return None;
        }
        let mut path = Vec::new();
        while edge != usize::MAX {
            path.push(edge);
            edge = reached[self.edges[edge].from]?.1;
        }
        Some((gain, path))
    }
}
