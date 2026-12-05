use std::{
    cmp::{Ordering, Reverse},
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
    fmt::Debug,
    hash::Hash,
    marker::PhantomData,
};

pub trait Graph<N, E = ()>
where
    N: Hash + Eq,
    E: Clone,
{
    fn outgoing(&self, n: &N) -> Option<HashMap<N, E>>;

    fn get(&self, n1: &N, n2: &N) -> Option<E> {
        self.outgoing(n1)?.get(n2).cloned()
    }

    fn has_edge(&self, n1: &N, n2: &N) -> bool {
        self.outgoing(n1).is_some_and(|out| out.contains_key(n2))
    }

    fn bfs<'a>(&'a self, root: N) -> BFS<'a, Self, N, E>
    where
        Self: Sized,
        N: Clone,
    {
        BFS::new(self, root)
    }

    fn a_star<'a, F, W>(&'a self, root: N, heuristic: F, weight: W) -> AStar<'a, Self, N, E, F, W>
    where
        Self: Sized,
        N: Clone,
        F: Fn(&N) -> usize,
        W: Fn(&E) -> usize,
    {
        AStar::new(self, root, heuristic, weight)
    }
}

impl<F, N, E> Graph<N, E> for F
where
    F: Fn(&N) -> Option<HashMap<N, E>>,
    N: Hash + Eq,
    E: Clone,
{
    fn outgoing(&self, n: &N) -> Option<HashMap<N, E>> {
        (self)(n)
    }
}

#[derive(Clone, Debug)]
pub struct HashGraph<N, E = ()>(HashMap<N, HashMap<N, E>>);

impl<N, E> Graph<N, E> for HashGraph<N, E>
where
    N: Hash + Eq + Clone,
    E: Clone,
{
    fn outgoing(&self, n: &N) -> Option<HashMap<N, E>> {
        self.0.get(n).cloned()
    }

    fn get(&self, n1: &N, n2: &N) -> Option<E> {
        self.0.get(n1)?.get(n2).cloned()
    }

    fn has_edge(&self, n1: &N, n2: &N) -> bool {
        self.0.get(n1).is_some_and(|es| es.contains_key(n2))
    }
}

impl<N, E> HashGraph<N, E>
where
    N: Hash + Eq,
{
    pub fn new() -> HashGraph<N, E> {
        HashGraph(HashMap::new())
    }

    pub fn insert(&mut self, n1: N, n2: N, e: E) {
        self.0.entry(n1).or_default().insert(n2, e);
    }

    pub fn remove(&mut self, n1: &N, n2: &N) -> Option<E> {
        self.0.get_mut(n1)?.remove(n2)
    }

    pub fn get_mut(&mut self, n1: &N, n2: &N) -> Option<&mut E> {
        self.0.get_mut(n1)?.get_mut(n2)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&N, &N, &E)> {
        self.0
            .iter()
            .flat_map(|(n1, es)| es.iter().map(move |(n2, e)| (n1, n2, e)))
    }

    pub fn into_iter(self) -> impl Iterator<Item = (N, N, E)>
    where
        N: Clone,
    {
        self.0
            .into_iter()
            .flat_map(|(n1, es)| es.into_iter().map(move |(n2, e)| (n1.clone(), n2, e)))
    }
}

impl<N, E> FromIterator<(N, N, E)> for HashGraph<N, E>
where
    N: Hash + Eq,
{
    fn from_iter<T: IntoIterator<Item = (N, N, E)>>(iter: T) -> Self {
        let mut new = Self::new();
        for (n1, n2, e) in iter {
            new.insert(n1, n2, e);
        }
        new
    }
}

pub struct BFS<'a, G, N, E>
where
    N: Hash + Eq,
    E: Clone,
    G: Graph<N, E>,
{
    graph: &'a G,
    visited: HashSet<N>,
    to_visit: VecDeque<N>,
    marker: PhantomData<E>,
}

impl<'a, G, N, E> BFS<'a, G, N, E>
where
    N: Hash + Eq + Clone,
    E: Clone,
    G: Graph<N, E>,
{
    fn new(graph: &'a G, root: N) -> Self {
        let mut to_visit = VecDeque::new();
        to_visit.push_back(root.clone());
        let mut visited = HashSet::new();
        visited.insert(root);
        BFS {
            graph,
            visited,
            to_visit,
            marker: PhantomData,
        }
    }
}

impl<'a, G, N, E> Iterator for BFS<'a, G, N, E>
where
    N: Hash + Eq + Debug + Clone,
    E: Clone,
    G: Graph<N, E>,
{
    type Item = N;
    fn next(&mut self) -> Option<Self::Item> {
        let next = self.to_visit.pop_front()?;
        self.graph.outgoing(&next).map(|nodes| {
            for node in nodes.keys() {
                if !self.visited.contains(node) {
                    self.to_visit.push_back(node.clone());
                    self.visited.insert(node.clone());
                }
            }
        });
        Some(next)
    }
}

struct AStarEntry<N> {
    node: N,
    f_score: usize,
}

impl<N> PartialEq for AStarEntry<N> {
    fn eq(&self, other: &Self) -> bool {
        self.f_score == other.f_score
    }
}

impl<N> Eq for AStarEntry<N> {}

impl<N> PartialOrd for AStarEntry<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Reverse(self.f_score).partial_cmp(&Reverse(other.f_score))
    }
}

impl<N> Ord for AStarEntry<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        Reverse(self.f_score).cmp(&Reverse(other.f_score))
    }
}

pub struct AStar<'a, G, N, E, H, W>
where
    N: Hash + Eq,
    E: Clone,
    G: Graph<N, E>,
    H: Fn(&N) -> usize,
    W: Fn(&E) -> usize,
{
    graph: &'a G,
    g_score: HashMap<N, usize>,
    to_visit: BinaryHeap<AStarEntry<N>>,
    heuristic: H,
    weight: W,
    marker: PhantomData<E>,
}

impl<'a, G, N, E, F, W> AStar<'a, G, N, E, F, W>
where
    N: Hash + Eq + Clone,
    E: Clone,
    G: Graph<N, E>,
    F: Fn(&N) -> usize,
    W: Fn(&E) -> usize,
{
    fn new(graph: &'a G, root: N, heuristic: F, weight: W) -> Self {
        let mut g_score = HashMap::new();
        g_score.insert(root.clone(), 0);
        let mut to_visit = BinaryHeap::new();
        to_visit.push(AStarEntry {
            node: root,
            f_score: 0,
        });
        AStar {
            graph,
            g_score,
            to_visit,
            heuristic,
            weight,
            marker: PhantomData,
        }
    }
}

impl<'a, G, N, E, F, W> Iterator for AStar<'a, G, N, E, F, W>
where
    N: Hash + Eq + Clone,
    E: Clone,
    G: Graph<N, E>,
    F: Fn(&N) -> usize,
    W: Fn(&E) -> usize,
{
    type Item = N;

    fn next(&mut self) -> Option<Self::Item> {
        let AStarEntry {
            node: next,
            f_score: _,
        } = self.to_visit.pop()?;
        let current_g_score = *self
            .g_score
            .get(&next)
            .expect("visited nodes have g scores");
        self.graph.outgoing(&next).map(|nodes| {
            for (node, edge) in nodes {
                let weight = (self.weight)(&edge);
                let new_g_score = self.g_score.entry(node.clone()).or_insert(usize::MAX);
                if current_g_score + weight < *new_g_score {
                    *new_g_score = current_g_score + weight;
                    let f_score = *new_g_score + (self.heuristic)(&node);
                    self.to_visit.retain(|entry| entry.node != node);
                    self.to_visit.push(AStarEntry { node, f_score });
                }
            }
        });
        Some(next)
    }
}
