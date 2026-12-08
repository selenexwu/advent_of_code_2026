use std::collections::HashMap;
use std::hash::Hash;

pub fn fac(n: usize) -> usize {
    (2..=n).product()
}

pub fn count<T, I>(iter: I) -> HashMap<T, u64>
where
    T: Eq + Hash,
    I: IntoIterator<Item = T>,
{
    let mut counts: HashMap<T, u64> = HashMap::new();
    iter.into_iter().for_each(|w| {
        counts.entry(w).and_modify(|c| *c += 1).or_insert(1);
    });
    counts
}

pub fn combinations<'a, T: Clone>(s: &'a [T], k: usize) -> Combinations<'a, T> {
    Combinations::new(s, k)
}

pub struct Combinations<'a, T> {
    slice: &'a [T],
    is: Vec<usize>,
    done: bool,
}

impl<'a, T: Clone> Combinations<'a, T> {
    fn new(s: &'a [T], k: usize) -> Self {
        assert!(k > 0);
        assert!(s.len() >= k);

        Combinations {
            slice: s,
            is: (0..k).rev().collect(),
            done: false,
        }
    }
}

impl<'a, T: Clone> Iterator for Combinations<'a, T> {
    type Item = Vec<T>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let mut res = Vec::new();
        for i in &self.is {
            res.push(self.slice[*i].clone());
        }
        res.reverse();

        let n = self.slice.len();
        let k = self.is.len();
        let mut fix_to = None;
        for i in 0..self.is.len() {
            if self.is[i] < n - 1 - i {
                self.is[i] += 1;
                break;
            }
            fix_to = Some(i);
        }

        fix_to.inspect(|fix_to| {
            if *fix_to == k - 1 {
                self.done = true;
            } else {
                for k in (0..=*fix_to).rev() {
                    self.is[k] = self.is[k + 1] + 1;
                }
            }
        });

        Some(res)
    }
}

pub fn quadratic_formula(a: f64, b: f64, c: f64) -> Option<(f64, f64)> {
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0.0 {
        return None;
    }
    let disc_sqrt = discriminant.sqrt();
    let sol1 = (-b + disc_sqrt) / (2.0 * a);
    let sol2 = (-b - disc_sqrt) / (2.0 * a);
    Some((sol1.min(sol2), sol1.max(sol2)))
}
