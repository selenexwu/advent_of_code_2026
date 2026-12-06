use std::ops::{Add, Index, IndexMut, Sub};

use parser_combinators::Parser;

use crate::parser_utils::chr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Add for Point {
    type Output = Point;

    fn add(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Self) -> Self::Output {
        Point {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl From<(i64, i64)> for Point {
    fn from(value: (i64, i64)) -> Self {
        Point {
            x: value.0,
            y: value.1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Grid<T> {
    items: Vec<T>,
    width: i64,
    height: i64,
}

impl<T> Grid<T> {
    pub fn new(grid: Vec<Vec<T>>) -> Self {
        let width = grid[0].len();
        let height = grid.len();
        Grid {
            items: grid.into_iter().flatten().collect(),
            width: width as i64,
            height: height as i64,
        }
    }

    pub fn width(&self) -> i64 {
        self.width
    }

    pub fn height(&self) -> i64 {
        self.height
    }

    pub fn show<F: Fn(&T) -> char>(&self, f: F) {
        for y in 0..self.height {
            for x in 0..self.width {
                print!("{}", f(&self[Point { x, y }]))
            }
            println!();
        }
    }

    pub fn in_bounds(&self, point: Point) -> bool {
        point.x >= 0 && point.x < self.width && point.y >= 0 && point.y < self.height
    }

    pub fn index_iter(&self) -> impl Iterator<Item = Point> + use<'_, T> {
        (0..self.height).flat_map(|y| (0..self.width).map(move |x| Point { x, y }))
    }

    pub fn neighbor_indices8(&self, point: Point) -> Vec<Point> {
        let mut neighbors: Vec<Point> = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }

                let new = point + Point { x: dx, y: dy };
                if self.in_bounds(new) {
                    neighbors.push(new);
                }
            }
        }
        neighbors
    }

    pub fn neighbors8(&self, point: Point) -> impl Iterator<Item = &T> {
        self.neighbor_indices8(point).into_iter().map(|p| &self[p])
    }

    pub fn find(&self, needle: &T) -> Option<Point>
    where
        T: Eq,
    {
        self.index_iter().filter(|i| self[*i] == *needle).next()
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    fn index(&self, index: Point) -> &Self::Output {
        &self.items[(index.y * self.width + index.x) as usize]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self.items[(index.y * self.width + index.x) as usize]
    }
}

pub fn parse_grid<'a, T, P: Parser<'a, char, O = T>>(p: P) -> impl Parser<'a, char, O = Grid<T>> {
    p.many1().sep_end_by(chr('\n')).map(Grid::new)
}
