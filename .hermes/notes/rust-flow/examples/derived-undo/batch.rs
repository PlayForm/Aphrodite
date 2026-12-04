//! The private ticket owns the observed outputs, their packed ranks, and the law.
use crate::algebra::Codec;
use std::alloc::Allocator;
use std::collections::TryReserveError;
use std::marker::PhantomData;

pub(crate) trait Law {
    const CODEC: &'static Codec;
}

#[derive(Debug)]
pub(crate) enum Refusal {
    OutsideDomain { index: usize, input: u8 },
    BitCountOverflow,
    Reserve(TryReserveError),
}

pub(crate) struct Refused<A: Allocator> {
    pub(crate) values: Vec<u8, A>,
    pub(crate) reason: Refusal,
}

#[must_use = "consume the ticket to undo or commit the batch"]
pub(crate) struct Ticket<L: Law, A: Allocator, B: Allocator> {
    values: Vec<u8, A>,
    journal: Vec<u8, B>,
    bits: usize,
    law: PhantomData<L>,
}

fn measure(codec: &Codec, values: &[u8]) -> Result<usize, Refusal> {
    let mut bits = 0usize;
    for (index, &input) in values.iter().enumerate() {
        if !codec.accepts(input) {
            return Err(Refusal::OutsideDomain { index, input });
        }
        let (output, _) = codec.forward(input);
        bits = bits.checked_add(usize::from(codec.width(output)))
            .ok_or(Refusal::BitCountOverflow)?;
    }
    Ok(bits)
}

fn write_rank(bytes: &mut [u8], cursor: &mut usize, width: u8, rank: u8) {
    for bit in 0..width {
        let position = *cursor;
        bytes[position / 8] |= ((rank >> bit) & 1) << (position % 8);
        *cursor += 1;
    }
}

fn read_rank(bytes: &[u8], cursor: &mut usize, width: u8) -> u8 {
    let mut rank = 0;
    for bit in 0..width {
        let position = *cursor;
        rank |= ((bytes[position / 8] >> (position % 8)) & 1) << bit;
        *cursor += 1;
    }
    rank
}

pub(crate) fn apply<L: Law, A: Allocator, B: Allocator>(
    mut values: Vec<u8, A>, allocator: B,
) -> Result<Ticket<L, A, B>, Refused<A>> {
    let codec = L::CODEC;
    let bits = match measure(codec, &values) {
        Ok(bits) => bits,
        Err(reason) => return Err(Refused { values, reason }),
    };

    let size = bits.div_ceil(8);
    let mut journal = Vec::new_in(allocator);
    if let Err(error) = journal.try_reserve_exact(size) {
        return Err(Refused { values, reason: Refusal::Reserve(error) });
    }
    journal.resize(size, 0u8);

    // Every modeled refusal precedes the first mutation of the caller's data.
    let mut cursor = 0;
    for value in &mut values {
        let (output, rank) = codec.forward(*value);
        write_rank(&mut journal, &mut cursor, codec.width(output), rank);
        *value = output;
    }
    Ok(Ticket { values, journal, bits, law: PhantomData })
}

impl<L: Law, A: Allocator, B: Allocator> Ticket<L, A, B> {
    pub(crate) fn view(&self) -> &[u8] { &self.values }
    pub(crate) fn journal_bits(&self) -> usize { self.bits }
    pub(crate) fn journal_bytes(&self) -> usize { self.journal.len() }

    pub(crate) fn commit(self) -> Vec<u8, A> { self.values }

    pub(crate) fn undo(mut self) -> Vec<u8, A> {
        let codec = L::CODEC;
        let mut cursor = 0;
        for value in &mut self.values {
            let rank = read_rank(&self.journal, &mut cursor, codec.width(*value));
            *value = codec.decode(*value, rank).expect("private ticket belongs to this law");
        }
        self.values
    }
}
