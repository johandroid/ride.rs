//! Approximate regional routes for forecast placement. Never turn-by-turn navigation.
use domain::geo::{Point, km};
use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    sync::LazyLock,
};

struct Edge {
    to: usize,
    way: u32,
    cost: u32,
}
struct RoadGraph {
    coords: Vec<Point>,
    first: Vec<usize>,
    edges: Vec<Edge>,
    rules: HashMap<(usize, u32), Vec<(u32, bool)>>,
}

static GRAPH: LazyLock<RoadGraph> =
    LazyLock::new(|| RoadGraph::read(include_bytes!("../roads.bin")));

pub struct Leg {
    pub line: Vec<Point>,
    pub distance: f64,
    pub offsets: [f64; 2],
}

impl RoadGraph {
    // Little-endian, trusted build artifact from tools/roads.py.
    fn read(mut bytes: &[u8]) -> Self {
        fn word(bytes: &mut &[u8]) -> u32 {
            let (n, tail) = bytes.split_at(4);
            *bytes = tail;
            u32::from_le_bytes(n.try_into().unwrap())
        }
        let count = word(&mut bytes) as usize;
        let edge_count = word(&mut bytes);
        let rule_count = word(&mut bytes);
        let coords: Vec<_> = (0..count)
            .map(|_| [0, 1].map(|_| word(&mut bytes) as f64 / 1e6))
            .collect();
        let mut first = vec![0; count + 1];
        let mut edges = Vec::with_capacity(edge_count as usize);
        for _ in 0..edge_count {
            let from = word(&mut bytes) as usize;
            let to = word(&mut bytes) as usize;
            let way = word(&mut bytes);
            let weight = bytes.split_off_first().unwrap();
            let cost = (km(coords[from], coords[to]) * 3600000. / f64::from(*weight)).ceil() as u32;
            first[from + 1] += 1;
            edges.push(Edge { to, way, cost });
        }
        for i in 1..first.len() {
            first[i] += first[i - 1];
        }
        let mut rules = HashMap::<_, Vec<_>>::new();
        for _ in 0..rule_count {
            let via = word(&mut bytes) as usize;
            let from = word(&mut bytes);
            let to = word(&mut bytes);
            let only = *bytes.split_off_first().unwrap() != 0;
            rules.entry((via, from)).or_default().push((to, only));
        }
        assert!(bytes.is_empty());
        Self {
            coords,
            first,
            edges,
            rules,
        }
    }
    fn snap(&self, [x, y]: Point) -> Option<usize> {
        self.coords
            .iter()
            .enumerate()
            .filter(|(i, p)| {
                self.first[*i] != self.first[*i + 1]
                    && (p[0] - x).abs() < 0.003
                    && (p[1] - y).abs() < 0.003
            })
            .map(|(i, &p)| (i, km([x, y], p)))
            .filter(|(_, d)| *d <= 0.2)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
    fn path(&self, start: usize, end: usize) -> Option<Leg> {
        if start == end {
            return None;
        }
        // Index by incoming edge to distinguish restricted turns at the same node.
        let root = self.edges.len();
        let mut parent = vec![u32::MAX; root];
        let mut scores = vec![u32::MAX; root];
        let mut queue = BinaryHeap::from([Reverse((0, 0u32, root, start))]);
        while let Some(Reverse((_, cost, incoming, pos))) = queue.pop() {
            if incoming != root && cost > scores[incoming] {
                continue;
            }
            if pos == end {
                let mut line = vec![];
                let mut edge = incoming;
                while edge != root {
                    line.push(self.coords[self.edges[edge].to]);
                    edge = parent[edge] as usize;
                }
                line.push(self.coords[start]);
                line.reverse();
                let distance = line.windows(2).map(|p| km(p[0], p[1])).sum();
                return Some(Leg {
                    line,
                    distance,
                    offsets: [0.; 2],
                });
            }
            let rules = self
                .edges
                .get(incoming)
                .and_then(|e| self.rules.get(&(pos, e.way)));
            for i in self.first[pos]..self.first[pos + 1] {
                let edge = &self.edges[i];
                let next = cost + edge.cost;
                if next >= scores[i]
                    || rules.is_some_and(|r| r.iter().any(|&(way, only)| (edge.way == way) != only))
                {
                    continue;
                }
                scores[i] = next;
                parent[i] = incoming as u32;
                let bound = (km(self.coords[edge.to], self.coords[end]) * 36000.) as u32;
                queue.push(Reverse((next + bound, next, i, edge.to)));
            }
        }
        None
    }
}
pub fn both(a: Point, b: Point) -> Option<[Leg; 2]> {
    let (x, y) = (GRAPH.snap(a)?, GRAPH.snap(b)?);
    let mut out = GRAPH.path(x, y)?;
    let mut back = GRAPH.path(y, x)?;
    out.offsets = [km(a, GRAPH.coords[x]), km(b, GRAPH.coords[y])];
    back.offsets = [out.offsets[1], out.offsets[0]];
    Some([out, back])
}

pub const PUBLIC: [Point; 2] = [[2.040231, 41.548850], [2.191555, 41.396546]];
#[test]
fn public_round_trip() {
    let [a, b] = PUBLIC;
    let [out, back] = both(a, b).unwrap();
    for leg in [&out, &back] {
        assert!(leg.offsets.iter().all(|d| *d < 0.001));
        assert!(leg.distance > 20. && leg.distance < 45.);
        assert!(domain::geo::sample(&leg.line).is_some());
        eprintln!("{} km, {} vertices", leg.distance, leg.line.len());
    }
    assert_ne!(out.line, back.line.into_iter().rev().collect::<Vec<_>>());
    assert!(both(a, a).is_none());
    assert!(both([0., 0.], b).is_none());
}
