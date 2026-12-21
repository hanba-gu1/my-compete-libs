use proconio::{input, marker::Usize1, source::RuntimeReadable};
use std::collections::HashSet;

pub struct UndirectedGraph(pub usize, pub usize);
impl RuntimeReadable for UndirectedGraph {
    type Output = Vec<HashSet<usize>>;
    fn read<R: std::io::BufRead, S: proconio::source::Source<R>>(
        self,
        source: &mut S,
    ) -> Self::Output {
        input! {
            from source,
            uv: [(Usize1, Usize1); self.1],
        }
        let mut graph = vec![HashSet::new(); self.0];
        for &(u, v) in &uv {
            graph[u].insert(v);
            graph[v].insert(u);
        }
        graph
    }
}
pub struct DirectedGraph(pub usize, pub usize);
impl RuntimeReadable for DirectedGraph {
    type Output = Vec<HashSet<usize>>;
    fn read<R: std::io::BufRead, S: proconio::source::Source<R>>(
        self,
        source: &mut S,
    ) -> Self::Output {
        input! {
            from source,
            uv: [(Usize1, Usize1); self.1],
        }
        let mut graph = vec![HashSet::new(); self.0];
        for &(u, v) in &uv {
            graph[u].insert(v);
        }
        graph
    }
}
