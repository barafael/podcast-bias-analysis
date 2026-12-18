//! Streaming brotli decoder for `rzworker_loader.js`. GitHub Pages compresses with gzip only and
//! browsers offer no brotli to scripts, but brotli makes the engine over 40 % smaller.
//!
//! Plain C interface without wasm-bindgen: for each chunk write it to `input(len)`,
//! call `push()` and read that many bytes at `output()`. One stream per instance.

use std::cell::RefCell;
use std::io::Write;

use brotli_decompressor::DecompressorWriter;

#[derive(Default)]
struct State {
    decoder: Option<DecompressorWriter<Vec<u8>>>,
    input: Vec<u8>,
    output: Vec<u8>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

/// Room for `len` bytes of compressed data.
#[unsafe(no_mangle)]
pub extern "C" fn input(len: usize) -> *mut u8 {
    STATE.with_borrow_mut(|s| {
        s.input.resize(len, 0);
        s.input.as_mut_ptr()
    })
}

/// Decodes the input; returns the number of bytes at [`output`], or -1 for corrupt data.
#[unsafe(no_mangle)]
pub extern "C" fn push() -> i32 {
    STATE.with_borrow_mut(|s| {
        let decoder = s
            .decoder
            .get_or_insert_with(|| DecompressorWriter::new(Vec::new(), 1 << 16));
        if decoder.write_all(&s.input).is_err() {
            return -1;
        }
        s.output.clear();
        std::mem::swap(&mut s.output, decoder.get_mut());
        s.output.len() as i32
    })
}

/// Checks that the stream is complete: 0 if so, -1 otherwise.
#[unsafe(no_mangle)]
pub extern "C" fn finish() -> i32 {
    STATE.with_borrow_mut(|s| match s.decoder.as_mut().map(|d| d.close()) {
        Some(Ok(())) => 0,
        _ => -1,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn output() -> *const u8 {
    STATE.with_borrow(|s| s.output.as_ptr())
}
