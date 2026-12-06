use std::collections::HashSet;

use crate::{
    graph::{Graph, HashGraph},
    grid::{Grid, Point},
    parser_utils::{chr, nat, whitespace},
    Day,
};
use parser_combinators::Parser;

pub struct Day6;

impl Day6 {
    fn untangle(input: <Day6 as Day>::Input) -> Grid<u16> {
        let graph: HashGraph<u16> = input
            .into_iter()
            .flat_map(|(x, ys)| ys.into_iter().flat_map(move |y| [(x, y, ()), (y, x, ())]))
            .collect();
        let max = *graph.iter().map(|t| t.0).max().unwrap();
        let with_outgoing = {
            let grid = &graph;
            move |i| {
                (0..=max)
                    .filter(move |n| grid.outgoing(&n).map(|m| m.len()).unwrap_or_default() == i)
            }
        };
        let corners = with_outgoing(2).collect::<HashSet<_>>();
        let edges = with_outgoing(3).collect::<HashSet<_>>();
        let centers = with_outgoing(4).collect::<HashSet<_>>();

        // Walk along one edge (which we'll define as the "top")
        let mut here = *corners.iter().next().unwrap();
        let mut edge = Vec::new();
        loop {
            // Take one step to another edge/corner node, and not backwards
            let next = *graph
                .outgoing(&here)
                .unwrap()
                .iter()
                .filter(|(there, _)| {
                    (edges.contains(&there) || corners.contains(&there))
                        && edge.last().is_none_or(|last| last != *there)
                })
                .next()
                .unwrap()
                .0;
            edge.push(here);
            here = next;

            if corners.contains(&here) {
                break;
            }
        }
        edge.push(here);

        let width = edge.len();
        let height = (edges.len() - 2 * (edge.len() - 2)) / 2 + 2;

        assert_eq!(width * height, corners.len() + edges.len() + centers.len());

        // Walk along each subsequent edge and build it based on connections to the previous edge
        let mut grid = vec![edge];
        for y in 1..height {
            // Take one step downwards, to the only unexplored neighbor of the start of the previous row
            let mut here = *graph
                .outgoing(&grid[y - 1][0])
                .unwrap()
                .iter()
                .filter(|(n, _)| {
                    **n != grid[y - 1][1] && if y > 1 { **n != grid[y - 2][0] } else { true }
                })
                .next()
                .unwrap()
                .0;
            assert!(edges.contains(&here) || y == height - 1 && corners.contains(&here));
            let mut row = Vec::new();
            // Step along the row sideways, staying connected to the previous row
            for x in 1..width {
                let next = *graph
                    .outgoing(&here)
                    .unwrap()
                    .iter()
                    .filter(|(there, _)| {
                        **there != grid[y - 1][x - 1] && graph.has_edge(&grid[y - 1][x], &there)
                    })
                    .next()
                    .unwrap()
                    .0;
                assert!(x == 1 || centers.contains(&here) || y == height - 1);
                row.push(here);
                here = next;
            }
            row.push(here);
            assert!(
                edges.contains(row.last().unwrap())
                    || y == height - 1 && corners.contains(row.last().unwrap())
            );
            grid.push(row);
        }
        Grid::new(grid)
    }
}

impl Day for Day6 {
    type Input = Vec<(u16, Vec<u16>)>;

    fn day_number() -> i32 {
        6
    }

    fn parse_easy<'a>() -> impl Parser<'a, char, O = Self::Input> {
        (nat().seql(chr('-')), nat().sep_by1(chr(','))).sep_end_by1(whitespace())
    }

    fn solve_easy(input: Self::Input) -> u64 {
        let grid = Self::untangle(input);
        grid[(grid.width() / 2, grid.height() / 2).into()].into()
    }

    fn solve_hard(input: Self::Input) -> u64 {
        let grid = Self::untangle(input);
        let targets: [Point; _] = [(47, 30).into(), (29, 59).into(), (56, 35).into()];
        let points: [Point; _] = [
            grid.find(&1).unwrap(),
            grid.find(&2).unwrap(),
            grid.find(&3).unwrap(),
        ];

        let offset = targets[0] - points[0];

        'outer: for i in 0..8 {
            for pi in 0..points.len() {
                if flip_and_rotate(points[pi] + offset, targets[0])[i] != targets[pi] {
                    continue 'outer;
                }
            }
            println!(
                "Answer: {:?}",
                flip_and_rotate(grid.find(&2026).unwrap() + offset, targets[0])[i]
            );
            return 0;
        }
        unreachable!()
    }
}

fn flip_and_rotate(p: Point, center: Point) -> [Point; 8] {
    let moved = p - center;
    [
        center + (moved.x, moved.y).into(),
        center + (moved.y, moved.x).into(),
        center + (-moved.x, moved.y).into(),
        center + (-moved.y, moved.x).into(),
        center + (moved.x, -moved.y).into(),
        center + (moved.y, -moved.x).into(),
        center + (-moved.x, -moved.y).into(),
        center + (-moved.y, -moved.x).into(),
    ]
}
