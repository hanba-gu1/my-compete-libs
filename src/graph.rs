use std::{
    collections::{HashMap, HashSet, VecDeque},
    hash::Hash,
};

pub trait DirectedGraphTrait {
    type NodeId: Copy + Eq + Hash;
    type NodeValue;
    fn all_nodes(&self) -> impl Iterator<Item = Self::NodeId>;
    fn neighbor_nodes(&self, node: Self::NodeId) -> Option<impl Iterator<Item = Self::NodeId>>;
    fn get_value(&self, node: Self::NodeId) -> Option<&Self::NodeValue>;
    fn bfs(&self, start: Self::NodeId) -> Bfs<'_, Self>
    where
        Self: Sized,
    {
        Bfs::new(self, start)
    }
}

pub trait UnDirectedGraphTrait: DirectedGraphTrait {}

pub trait SimpleGraphTrait: DirectedGraphTrait {}

pub trait ConnectedGraphTrait: UnDirectedGraphTrait {}

pub trait TreeGraphTrait: SimpleGraphTrait + ConnectedGraphTrait {}

pub struct Bfs<'a, G: DirectedGraphTrait> {
    graph: &'a G,
    depths: HashMap<G::NodeId, usize>,
    prev: HashMap<G::NodeId, G::NodeId>,
    queue: VecDeque<G::NodeId>,
}
impl<'a, G: DirectedGraphTrait> Bfs<'a, G> {
    fn new(graph: &'a G, start: G::NodeId) -> Self {
        let mut depths = HashMap::new();
        depths.insert(start, 0);
        Self {
            graph,
            depths,
            prev: HashMap::new(),
            queue: [start].into(),
        }
    }
    pub fn path_to(mut self, goal: G::NodeId) -> Option<Vec<G::NodeId>> {
        for p in self.by_ref() {
            if p == goal {
                break;
            }
        }
        let mut path = vec![goal];
        let mut p = goal;
        while let Some(&prev) = self.prev.get(&p) {
            path.push(prev);
            p = prev;
        }
        path.reverse();
        Some(path)
    }
}
impl<'a, G: DirectedGraphTrait> Iterator for Bfs<'a, G> {
    type Item = G::NodeId;
    fn next(&mut self) -> Option<Self::Item> {
        let p = self.queue.pop_front()?;
        let depth = *self.depths.get(&p)?;
        for np in self.graph.neighbor_nodes(p)? {
            if self.depths.contains_key(&np) {
                continue;
            }
            self.depths.insert(np, depth + 1);
            self.prev.insert(np, p);
            self.queue.push_back(np);
        }

        Some(p)
    }
}

pub struct NMGraph {
    pub n: usize,
    pub neighbors: Vec<HashSet<usize>>,
}
impl NMGraph {
    pub fn new(n: usize, uv: &[(usize, usize)]) -> Self {
        let mut neighbors = vec![HashSet::new(); n];
        for &(u, v) in uv {
            neighbors[u].insert(v);
            neighbors[v].insert(u);
        }
        Self { n, neighbors }
    }
}
impl DirectedGraphTrait for NMGraph {
    type NodeId = usize;
    type NodeValue = ();
    fn all_nodes(&self) -> impl Iterator<Item = Self::NodeId> {
        0..self.n
    }
    fn neighbor_nodes(&self, node: Self::NodeId) -> Option<impl Iterator<Item = Self::NodeId>> {
        Some(self.neighbors.get(node)?.iter().copied())
    }
    fn get_value(&self, _: Self::NodeId) -> Option<&Self::NodeValue> {
        Some(&())
    }
}
