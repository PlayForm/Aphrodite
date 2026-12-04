// The expression must be evaluable in a Rust const context.
macro_rules! behavior {
    ($name:ident, domain = $domain:expr, |$input:ident| $body:expr) => {
        const $name: $crate::algebra::Map = {
            let n: usize = $domain;
            assert!(n > 0 && n <= 256, "domain must contain 1..=256 inputs");
            let mut image = [0u8; 256];
            let mut i = 0usize;
            while i < n {
                let $input = i as u8;
                image[i] = $body;
                i += 1;
            }
            $crate::algebra::Map::new(n, image)
        };
    };
}

macro_rules! reversible {
    ($module:ident, map = $map:path, budget_bits = $budget:literal) => {
        pub(crate) mod $module {
            use $crate::algebra::{Codec, Map};
            use $crate::batch::{self, Refused, Ticket};
            use std::alloc::Allocator;

            const SOURCE: Map = $map;
            const DERIVED: Codec = Codec::derive(SOURCE);
            pub(crate) const MAX_BITS: u8 = DERIVED.max_bits();
            const _: () = assert!(DERIVED.certifies(&SOURCE), "invalid inverse");
            const _: () = assert!(MAX_BITS <= $budget, "insufficient undo budget");
            static TABLE: Codec = DERIVED;

            // Distinct module per declaration makes the law part of the ticket type.
            pub(crate) struct Tag;
            impl batch::Law for Tag {
                const CODEC: &'static Codec = &TABLE;
            }

            pub(crate) fn apply<A: Allocator, B: Allocator>(
                values: Vec<u8, A>, allocator: B,
            ) -> Result<Ticket<Tag, A, B>, Refused<A>> {
                batch::apply::<Tag, A, B>(values, allocator)
            }
        }
    };
}
