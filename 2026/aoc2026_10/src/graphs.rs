use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::Hash;
use std::ops::Add;

pub trait Graph {
    type Node: Copy + Eq + Hash + Ord;
    type Edge: Copy;
    type Cost: Copy + PartialOrd + Ord + Add<Output = Self::Cost> + Default;

    //fn nodes(&self) -> impl Iterator<Item = Self::Node>;
    fn edges(&self, node: Self::Node) -> impl Iterator<Item = Self::Edge>;
    fn target(&self, edge: Self::Edge) -> Self::Node;
    fn edge_cost(&self, edge: Self::Edge) -> Self::Cost;
    //fn node_cost(&self, node: Self::Node) -> Self::Cost;

    fn a_star(
        &self,
        initial: &[Self::Node],
        mut include: impl FnMut((Self::Cost, Self::Node)) -> bool,
        mut stop: impl FnMut((Self::Cost, Self::Node)) -> bool,
        mut heuristic: impl FnMut(Self::Node) -> Self::Cost
    ) -> Vec<(Self::Cost, Self::Node)>
    {
        let mut visited = HashMap::new();
        let mut queue = BinaryHeap::new();

        let mut res = Vec::new();

        for &n in initial { queue.push(Reverse(
            (
                Self::Cost::default() + heuristic(n),
                Self::Cost::default(),
                n
            )
        )); }

        while let Some(Reverse((h, cost, n))) = queue.pop() {
            //if visited.contains_key(&n) { continue }
            if let Some(c) = visited.get(&n) && *c <= cost { continue; }

            if include((cost, n)) { res.push((cost, n)); }
            if stop((cost, n)) { break; }

            visited.insert(n);

            for e in self.edges(n) {
                let c1 = self.edge_cost(e);
                let n = self.target(e);
                if visited.contains(&n) { continue }
                queue.push(Reverse((cost.add(c1), n)));
            }
        }

        res

        res
    }

    fn bfs(
        &self,
        initial: &[Self::Node],
        mut include: impl FnMut((Self::Cost, Self::Node)) -> bool,
        mut stop: impl FnMut((Self::Cost, Self::Node)) -> bool
    ) -> Vec<(Self::Cost, Self::Node)> {
        let mut visited = HashSet::new();
        let mut queue = BinaryHeap::new();

        for &n in initial { queue.push(Reverse((Self::Cost::default(), n))); }

        let mut res = Vec::new();

        while let Some(Reverse((cost, n))) = queue.pop() {
            if visited.contains(&n) { continue }

            if include((cost, n)) { res.push((cost, n)); }
            if stop((cost, n)) { break; }

            visited.insert(n);

            for e in self.edges(n) {
                let c1 = self.edge_cost(e);
                let n = self.target(e);
                if visited.contains(&n) { continue }
                queue.push(Reverse((cost.add(c1), n)));
            }
        }

        res
    }

    fn bfs_nocost(
        &self,
        initial: &[Self::Node],
        mut include: impl FnMut(Self::Node) -> bool,
        mut stop: impl FnMut(Self::Node) -> bool
    ) -> Vec<Self::Node>
    {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();

        for &n in initial { queue.push_back(n); }

        let mut res = Vec::new();

        while let Some(n) = queue.pop_front() {
            if visited.contains(&n) { continue }

            if include(n) { res.push(n); }
            if stop(n) { break; }

            visited.insert(n);

            for e in self.edges(n) {
                let n = self.target(e);
                if visited.contains(&n) { continue }
                queue.push_back(n);
            }
        }

        res
    }
}