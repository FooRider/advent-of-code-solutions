use std::collections::{HashSet, VecDeque};
use std::hash::Hash;
use std::ops::Add;

pub trait Graph {
    type Node: Copy + Eq + Hash;
    type Edge: Copy;
    type Cost: Copy + PartialOrd + Add<Output = Self::Cost>;

    //fn nodes(&self) -> impl Iterator<Item = Self::Node>;
    fn edges(&self, node: Self::Node) -> impl Iterator<Item = Self::Edge>;
    fn target(&self, edge: Self::Edge) -> Self::Node;
    //fn edge_cost(&self, edge: Self::Edge) -> Self::Cost;
    //fn node_cost(&self, node: Self::Node) -> Self::Cost;

    fn bfs(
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