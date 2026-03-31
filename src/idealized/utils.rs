use std::cmp::min;

use crate::curve::*;

pub fn sample_fr(mut rng: impl Rng, n: usize) -> Vec<Fr> {
    (0..n).map(|_| Fr::rand(&mut rng)).collect()
}

pub fn share_secret(mut rng: impl Rng, secret: Fr, n: usize) -> Vec<Fr> {
    let mut shares = sample_fr(&mut rng, n - 1);
    let sum = shares.iter().sum::<Fr>();
    shares.push(secret - sum);
    shares
}

pub fn can_decrypt(key: &Vec<String>, ct: &Vec<String>) -> bool {
    let not_longer = key.len() <= ct.len();
    let prefix_matches = key.iter().zip(ct.iter()).all(|(x, y)| x == y);
    not_longer && prefix_matches
}

pub fn chunks(range: usize, size: usize) -> impl Iterator<Item = (usize, (usize, usize))> {
    let chunks = Chunks::new(0, range, size);
    (0..).zip(chunks)
}

struct Chunks {
    start: usize,
    end: usize,
    size: usize,
    curr: usize,
}

impl Chunks {
    fn new(start: usize, end: usize, size: usize) -> Self {
        assert!(start < end);
        assert!(size > 0);
        Chunks {
            start,
            end,
            size,
            curr: 0,
        }
    }
}

impl Iterator for Chunks {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        if self.curr * self.size >= self.end - self.start {
            return None;
        }

        let low = self.start + self.curr * self.size;
        let high = min(low + self.size, self.end);
        self.curr += 1;
        Some((low, high))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single_chunk() {
        let chunks = Chunks::new(0, 4, 10);
        let res = chunks.collect::<Vec<(usize, usize)>>();
        assert_eq!(res.len(), 1);
        assert_eq!(res[0], (0, 4));
    }

    #[test]
    fn test_multi_chunks() {
        let chunks = Chunks::new(0, 7, 3);
        let res = chunks.collect::<Vec<(usize, usize)>>();
        assert_eq!(res.len(), 3);
        assert_eq!(res[0], (0, 3));
        assert_eq!(res[1], (3, 6));
        assert_eq!(res[2], (6, 7));
    }

    #[test]
    fn test_multi_chunks_even_divide() {
        let chunks = Chunks::new(0, 7, 2);
        let res = chunks.collect::<Vec<(usize, usize)>>();
        assert_eq!(res.len(), 4);
        assert_eq!(res[0], (0, 2));
        assert_eq!(res[1], (2, 4));
        assert_eq!(res[2], (4, 6));
        assert_eq!(res[3], (6, 7));
    }

    #[test]
    fn test_unary_chunks() {
        let chunks = Chunks::new(0, 3, 1);
        let res = chunks.collect::<Vec<(usize, usize)>>();
        assert_eq!(res.len(), 3);
        assert_eq!(res[0], (0, 1));
        assert_eq!(res[1], (1, 2));
        assert_eq!(res[2], (2, 3));
    }

    #[test]
    fn test_chunks_offset() {
        let chunks = Chunks::new(5, 14, 4);
        let res = chunks.collect::<Vec<(usize, usize)>>();
        assert_eq!(res.len(), 3);
        assert_eq!(res[0], (5, 9));
        assert_eq!(res[1], (9, 13));
        assert_eq!(res[2], (13, 14));
    }
}
