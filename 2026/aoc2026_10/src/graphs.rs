use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::fmt::Debug;
use std::hash::Hash;
use std::ops::Add;

pub trait Graph {
    type Node: Clone + Eq + Hash + Ord + Debug;
    type Edge: Clone;
    type Cost: Copy + PartialOrd + Ord + Add<Output = Self::Cost> + Default + Debug;

    //fn nodes(&self) -> impl Iterator<Item = Self::Node>;
    fn edges(&self, node: &Self::Node) -> impl Iterator<Item = Self::Edge>;
    fn target(&self, edge: &Self::Edge) -> Self::Node;
    fn edge_cost(&self, edge: &Self::Edge) -> Self::Cost;
    //fn node_cost(&self, node: Self::Node) -> Self::Cost;

    fn a_star(
        &self,
        initial: &[Self::Node],
        mut include: impl FnMut((Self::Cost, &Self::Node)) -> bool,
        mut stop: impl FnMut((Self::Cost, &Self::Node)) -> bool,
        mut heuristic: impl FnMut(&Self::Node) -> Self::Cost
    ) -> Vec<(Self::Cost, Self::Node)>
    {
        let mut visited = HashMap::new();
        let mut queue = BinaryHeap::new();

        let mut res = Vec::new();

        for n in initial {
            queue.push(Reverse(
            (
                Self::Cost::default() + heuristic(n),
                Self::Cost::default(),
                n.clone()
            )));
        }

        //let mut best = HashMap::new();

        while let Some(Reverse((_h, cost, n))) = queue.pop() {
            //println!("{:?}\t{:?}\t{:?}", _h, cost, n);

            if let Some(c) = visited.get(&n) && *c <= cost { continue; }

            if include((cost, &n)) { res.push((cost, n.clone())); }
            if stop((cost, &n)) { break; }

            visited.insert(n.clone(), cost);

            for e in self.edges(&n) {
                let c1 = self.edge_cost(&e);
                let n = self.target(&e);
                if visited.contains_key(&n) { continue }

                let h = heuristic(&n);
                let c1 = cost.add(c1);

                // if best.get(&n).is_some_and(|&b| b <= c1) { continue; }
                // best.insert(n.clone(), c1);
                queue.push(Reverse((c1 + h, c1, n)));
            }
        }

        res
    }

    fn bfs(
        &self,
        initial: &[Self::Node],
        mut include: impl FnMut((Self::Cost, &Self::Node)) -> bool,
        mut stop: impl FnMut((Self::Cost, &Self::Node)) -> bool
    ) -> Vec<(Self::Cost, Self::Node)> {
        let mut visited = HashSet::new();
        let mut queue = BinaryHeap::new();

        for n in initial { queue.push(Reverse((Self::Cost::default(), n.clone()))); }

        let mut res = Vec::new();

        while let Some(Reverse((cost, n))) = queue.pop() {
            if visited.contains(&n) { continue }

            if include((cost, &n)) { res.push((cost, n.clone())); }
            if stop((cost, &n)) { break; }

            visited.insert(n.clone());

            for e in self.edges(&n) {
                let c1 = self.edge_cost(&e);
                let n = self.target(&e);
                if visited.contains(&n) { continue }
                queue.push(Reverse((cost.add(c1), n)));
            }
        }

        res
    }

    fn bfs_nocost(
        &self,
        initial: &[Self::Node],
        mut include: impl FnMut(&Self::Node) -> bool,
        mut stop: impl FnMut(&Self::Node) -> bool
    ) -> Vec<Self::Node>
    {
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();

        for n in initial { queue.push_back(n.clone()); }

        let mut res = Vec::new();

        while let Some(n) = queue.pop_front() {
            if visited.contains(&n) { continue }

            if include(&n) { res.push(n.clone()); }
            if stop(&n) { break; }

            visited.insert(n.clone());

            for e in self.edges(&n) {
                let n = self.target(&e);
                if visited.contains(&n) { continue }
                queue.push_back(n);
            }
        }

        res
    }
}