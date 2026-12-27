//! Long work on the graphics card in pieces, where the card also draws the desktop ([`crate::Turns::On`]).
//!
//! Windows resets a card that does not let other work in within about two seconds, and RePixel then loses the card
//! until it is started again. Some cards can stop only between two calculations, so neither a single calculation nor
//! what is handed to the card at once may keep it busy for long. The transformers' large layers are the long ones:
//! 4096 tokens through a layer of 2560 × 10240, and longer while Burn tries its slower kernels on them in a session's
//! first tile. What they do is one token's own, so a stretch of tokens at a time gives the same result.

use crate::Fault;
use crate::runner::sync;
use burn::prelude::*;
use std::ops::Range;

/// Tokens Fine detail's layers take at once where they go in pieces. Half as many made a tile about 10% slower on an
/// M5 Pro, this many did not.
pub(crate) const TOKENS_AT_ONCE: usize = 1024;

/// What `layers` makes of `tokens` tokens, `[tokens, _]` each: all of them at once (`at_once` is `None`), or
/// `at_once` at a time, the card finishing each piece before the next is handed to it.
pub(crate) fn by_tokens<const N: usize>(
    device: &Device,
    tokens: usize,
    at_once: Option<usize>,
    layers: impl Fn(Range<usize>) -> [Tensor<2>; N],
) -> Result<[Tensor<2>; N], Fault> {
    let at_once = at_once.unwrap_or(tokens).max(1);
    if at_once >= tokens {
        return Ok(layers(0..tokens));
    }
    let mut made: [Vec<Tensor<2>>; N] = std::array::from_fn(|_| Vec::with_capacity(tokens.div_ceil(at_once)));
    for first in (0..tokens).step_by(at_once) {
        let pieces = layers(first..(first + at_once).min(tokens));
        made.iter_mut().zip(pieces).for_each(|(made, piece)| made.push(piece));
        sync(device, "a block")?;
    }
    Ok(made.map(|pieces| Tensor::cat(pieces, 0)))
}
