//! Methods of a type with a lifetime parameter. The register names them by
//! the owner with its lifetime as the impl writes it (`Cursor<'a>::step`,
//! `Cursor<'_>::record`); the MIR dump keys their bodies by the owner
//! without it (`Cursor::step`, `Cursor::record`).

/// A cursor over borrowed bytes.
pub struct Cursor<'a> {
    /// The bytes.
    pub bytes: &'a [u8],
    /// The position.
    pub at: usize,
}

impl<'a> Cursor<'a> {
    /// The position before the step, with the cursor moved one byte on
    /// while bytes remain: a result beside a write through `&mut self`,
    /// which the surface lift leaves to the MIR path.
    pub fn step(&mut self) -> usize {
        let was = self.at;
        if self.at < self.bytes.len() {
            self.at += 1;
        }
        was
    }
}

impl Cursor<'_> {
    /// The position, recorded in a `Cell` too: interior mutability, which
    /// the MIR path does not translate either, so the row stays the
    /// surface lift's.
    pub fn record(&mut self, seen: &std::cell::Cell<usize>) -> usize {
        seen.set(self.at);
        self.at
    }
}
