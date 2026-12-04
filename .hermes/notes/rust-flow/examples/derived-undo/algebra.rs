//! Pure, finite, total maps. A domain is the integer interval 0..size.
const SIZE: usize = 256;

#[derive(Clone, Copy)]
pub(crate) struct Map {
    domain: usize,
    image: [u8; SIZE],
}

impl Map {
    pub(crate) const fn new(domain: usize, image: [u8; SIZE]) -> Self {
        assert!(domain > 0 && domain <= SIZE, "domain must contain 1..=256 inputs");
        Self { domain, image }
    }

    /// Relift the whole composite as one map before deriving its inverse.
    pub(crate) const fn then(self, next: Self) -> Self {
        let mut image = [0; SIZE];
        let mut i = 0;
        while i < self.domain {
            let middle = self.image[i] as usize;
            assert!(middle < next.domain, "an output cannot enter the next domain");
            image[i] = next.image[middle];
            i += 1;
        }
        Self::new(self.domain, image)
    }
}

const fn bits_for(count: u16) -> u8 {
    let mut last = count.saturating_sub(1);
    let mut bits = 0;
    while last > 0 {
        bits += 1;
        last >>= 1;
    }
    bits
}

/// Preimages of y are stored consecutively, beginning at base[y].
pub(crate) struct Codec {
    map: Map,
    count: [u16; SIZE],
    base: [u16; SIZE],
    rank: [u8; SIZE],
    predecessor: [u8; SIZE],
    max_bits: u8,
}

impl Codec {
    pub(crate) const fn derive(map: Map) -> Self {
        let mut count = [0u16; SIZE];
        let mut rank = [0u8; SIZE];
        let mut input = 0;
        while input < map.domain {
            let output = map.image[input] as usize;
            // At most 255 inputs can already have been assigned.
            rank[input] = count[output] as u8;
            count[output] += 1;
            input += 1;
        }

        let mut base = [0u16; SIZE];
        let mut total = 0u16;
        let mut max_bits = 0;
        let mut output = 0;
        while output < SIZE {
            base[output] = total;
            total += count[output];
            let bits = bits_for(count[output]);
            if bits > max_bits {
                max_bits = bits;
            }
            output += 1;
        }

        let mut predecessor = [0; SIZE];
        input = 0;
        while input < map.domain {
            let output = map.image[input] as usize;
            let index = base[output] as usize + rank[input] as usize;
            predecessor[index] = input as u8;
            input += 1;
        }
        Self { map, count, base, rank, predecessor, max_bits }
    }

    pub(crate) const fn max_bits(&self) -> u8 { self.max_bits }

    pub(crate) const fn accepts(&self, input: u8) -> bool {
        (input as usize) < self.map.domain
    }

    /// Internal callers have already established accepts(input).
    pub(crate) const fn forward(&self, input: u8) -> (u8, u8) {
        (self.map.image[input as usize], self.rank[input as usize])
    }

    pub(crate) const fn width(&self, output: u8) -> u8 {
        bits_for(self.count[output as usize])
    }

    pub(crate) const fn decode(&self, output: u8, rank: u8) -> Option<u8> {
        let y = output as usize;
        if rank as u16 >= self.count[y] {
            return None;
        }
        Some(self.predecessor[self.base[y] as usize + rank as usize])
    }

    /// Independent counts and a round trip for every declared input.
    pub(crate) const fn certifies(&self, source: &Map) -> bool {
        if self.map.domain != source.domain { return false; }
        let mut counts = [0u16; SIZE];
        let mut i = 0;
        while i < source.domain {
            let (y, rank) = self.forward(i as u8);
            if y != source.image[i] { return false; }
            match self.decode(y, rank) {
                Some(x) if x as usize == i => {}
                _ => return false,
            }
            counts[y as usize] += 1;
            i += 1;
        }
        let mut i = 0;
        let mut biggest = 0u16;
        while i < SIZE {
            if counts[i] != self.count[i] { return false; }
            if counts[i] > biggest { biggest = counts[i]; }
            i += 1;
        }
        // Check the stated worst-case width is sufficient and sharp.
        let capacity = 1u16 << self.max_bits;
        capacity >= biggest && (self.max_bits == 0 || capacity / 2 < biggest)
    }
}
