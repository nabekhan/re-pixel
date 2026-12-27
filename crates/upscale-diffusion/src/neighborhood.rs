//! The light version's attention, as places on the token grid: each token attends to a square window around it, 31 tokens
//! a side, moved inwards at the grid's edges so that every token sees as many. Both engines compute it the same way.
//!
//! The grid is cut into chunks of 16 x 16 tokens. A chunk's tokens attend at once to the keys their windows cover
//! together, with a mask that hides from each token the keys outside its own window. A chunk in a corner needs no mask:
//! its tokens all have the same window. A 64 x 64 grid makes 16 chunks and three different masks, and holds 256 x 2,116
//! scores a head at the most, against 4,096 x 4,096 for attention over the whole grid.

use std::ops::Range;

/// A window's side, in tokens, on a grid at least as large.
const WINDOW: usize = 31;
/// A chunk's side, in tokens.
const CHUNK: usize = 16;

/// Tokens that attend together: their rows and columns, those of the keys they see, and the mask that applies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chunk {
    pub(crate) rows: Range<usize>,
    pub(crate) columns: Range<usize>,
    pub(crate) key_rows: Range<usize>,
    pub(crate) key_columns: Range<usize>,
    /// Its place in [`Neighborhood::masks`]; `None` where every token sees every key.
    pub(crate) mask: Option<usize>,
}

impl Chunk {
    pub(crate) fn queries(&self) -> usize {
        self.rows.len() * self.columns.len()
    }

    pub(crate) fn keys(&self) -> usize {
        self.key_rows.len() * self.key_columns.len()
    }
}

/// Keys hidden from a chunk's tokens, `[queries, keys]` in row order; true is hidden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Mask {
    pub(crate) queries: usize,
    pub(crate) keys: usize,
    pub(crate) hidden: Vec<bool>,
}

/// The whole grid's chunks and their masks, each different one once.
#[derive(Debug)]
pub(crate) struct Neighborhood {
    pub(crate) chunks: Vec<Chunk>,
    pub(crate) masks: Vec<Mask>,
}

/// A run of tokens along one axis: their places, the keys their windows cover, and where each one's window starts.
struct Span {
    queries: Range<usize>,
    keys: Range<usize>,
    starts: Vec<usize>,
    window: usize,
}

impl Span {
    /// Whether the token at `query` sees the key at `key`, both counted from the span's own starts.
    fn sees(&self, query: usize, key: usize) -> bool {
        let key = self.keys.start + key;
        self.starts.get(query).is_some_and(|start| (*start..start + self.window).contains(&key))
    }
}

/// The spans of an axis `side` tokens long.
fn spans(side: usize) -> Vec<Span> {
    let largest = side.min(WINDOW);
    let window = if largest.is_multiple_of(2) { largest.saturating_sub(1) } else { largest };
    (0..side)
        .step_by(CHUNK)
        .map(|first| {
            let queries = first..(first + CHUNK).min(side);
            let starts: Vec<usize> = queries.clone().map(|q| q.saturating_sub(window / 2).min(side - window)).collect();
            let keys = starts.first().copied().unwrap_or(0)..starts.last().copied().unwrap_or(0) + window;
            Span { queries, keys, starts, window }
        })
        .collect()
}

impl Neighborhood {
    /// The chunks of a grid `side` tokens square.
    pub(crate) fn new(side: usize) -> Neighborhood {
        let spans = spans(side);
        let mut masks: Vec<Mask> = Vec::new();
        let mut chunks = Vec::with_capacity(spans.len() * spans.len());
        for r in &spans {
            for c in &spans {
                let mut hidden = Vec::with_capacity(r.queries.len() * c.queries.len() * r.keys.len() * c.keys.len());
                for (qr, qc) in (0..r.queries.len()).flat_map(|qr| (0..c.queries.len()).map(move |qc| (qr, qc))) {
                    for kr in 0..r.keys.len() {
                        let row = r.sees(qr, kr);
                        hidden.extend((0..c.keys.len()).map(|kc| !(row && c.sees(qc, kc))));
                    }
                }
                let mask = hidden.contains(&true).then(|| {
                    let mask = Mask { queries: r.queries.len() * c.queries.len(), keys: r.keys.len() * c.keys.len(), hidden };
                    masks.iter().position(|m| *m == mask).unwrap_or_else(|| {
                        masks.push(mask);
                        masks.len() - 1
                    })
                });
                chunks.push(Chunk { rows: r.queries.clone(), columns: c.queries.clone(), key_rows: r.keys.clone(), key_columns: c.keys.clone(), mask });
            }
        }
        Neighborhood { chunks, masks }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The chunks and masks together show each token exactly its window: the square of 31 around it (the largest odd side
    /// on a smaller grid), moved inwards at the edges.
    #[test]
    fn every_token_sees_exactly_the_window_around_it() {
        for side in [4, 20, 33, 64] {
            let all = Neighborhood::new(side);
            let window = if side >= 31 { 31 } else { side - 1 + side % 2 };
            let start = |at: usize| (at as i64 - window as i64 / 2).clamp(0, (side - window) as i64) as usize;
            let mut seen = vec![0; side * side];
            for chunk in &all.chunks {
                for (i, (row, column)) in chunk.rows.clone().flat_map(|r| chunk.columns.clone().map(move |c| (r, c))).enumerate() {
                    seen[row * side + column] += 1;
                    let keys = chunk.key_rows.clone().flat_map(|r| chunk.key_columns.clone().map(move |c| (r, c)));
                    let ours: Vec<_> =
                        keys.enumerate().filter(|(k, _)| chunk.mask.is_none_or(|m| !all.masks[m].hidden[i * chunk.keys() + k])).map(|(_, at)| at).collect();
                    let window: Vec<_> = (start(row)..start(row) + window).flat_map(|r| (start(column)..start(column) + window).map(move |c| (r, c))).collect();
                    assert_eq!(ours, window, "token ({row}, {column}) of {side}");
                }
            }
            assert!(seen.iter().all(|n| *n == 1), "every token is in one chunk, on a grid of {side}");
        }
    }
}
