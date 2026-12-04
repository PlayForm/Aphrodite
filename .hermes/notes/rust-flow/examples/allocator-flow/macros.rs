// The site supplies binding names so each selected arm can refer to its inputs.
macro_rules! select {
    (
        source($source:expr) as $held:ident;
        candidate($candidate:expr) as $item:ident;
        apply($attempt:expr);
        missing => $missing:expr;
        declined($err:ident) => $declined:expr;
        ready($out:ident) => $ready:expr $(;)?
    ) => {{
        let $held = $source;
        match $candidate {
            ::core::option::Option::None => $missing,
            ::core::option::Option::Some($item) => match $attempt {
                ::core::result::Result::Err($err) => $declined,
                ::core::result::Result::Ok($out) => $ready,
            },
        }
    }};
}

macro_rules! counter_flow {
    ($module:ident : $word:ty, overflow = $mode:ident, undo = $undo:ident) => {
        pub(crate) mod $module {
            use $crate::storage::Slot;
            use std::alloc::Allocator;

            type Word = $word;
            type Evidence = counter_flow!(@evidence $undo, Word);
            type Tail = std::vec::IntoIter<Word>;

            pub(crate) struct Remainder<A: Allocator> {
                slot: Slot<Word, A>,
                pub(crate) delta: Word,
                entry: Evidence,
            }

            impl<A: Allocator> Remainder<A> {
                pub(crate) fn value(&self) -> Word { *self.slot.value() }
                pub(crate) fn recover(self) -> Slot<Word, A> { self.slot }
                counter_flow!(@rollback $undo);
            }

            counter_flow!(@interface $mode);

            pub(crate) fn start<A: Allocator>(slot: Slot<Word, A>, deltas: Vec<Word>) -> Step<A> {
                let entry = counter_flow!(@remember $undo, slot);
                run(slot, deltas.into_iter(), entry)
            }

            fn run<A: Allocator>(mut slot: Slot<Word, A>, mut rest: Tail, entry: Evidence) -> Step<A> {
                loop {
                    select! {
                        source(&mut slot) as cell;
                        candidate(rest.next()) as delta;
                        apply((*cell.value()).checked_add(delta).ok_or(delta));
                        missing => return Step::Done(slot);
                        declined(attempted) => return counter_flow!(@interrupt $mode,
                            Remainder { slot, delta: attempted, entry }, rest);
                        ready(next) => *cell.value_mut() = next;
                    }
                }
            }
        }
    };
    (@evidence entry, $word:ty) => { $word };
    (@evidence discard, $word:ty) => { () };
    (@remember entry, $slot:ident) => { *$slot.value() };
    (@remember discard, $slot:ident) => { () };
    (@rollback entry) => {
        pub(crate) fn rollback(mut self) -> Slot<Word, A> {
            *self.slot.value_mut() = self.entry;
            self.slot
        }
    };
    (@rollback discard) => {};
    (@interface stop) => {
        pub(crate) enum Step<A: Allocator> {
            Done(Slot<Word, A>),
            Stopped(Remainder<A>),
        }
    };
    (@interface ask) => {
        pub(crate) enum Step<A: Allocator> {
            Done(Slot<Word, A>),
            Waiting(Decision<A>),
        }
        pub(crate) struct Decision<A: Allocator> {
            pub(crate) state: Remainder<A>,
            rest: Tail,
        }
        impl<A: Allocator> Decision<A> {
            pub(crate) fn resume_wrapping(self) -> Step<A> {
                let Remainder { mut slot, delta, entry } = self.state;
                let next = (*slot.value()).wrapping_add(delta);
                *slot.value_mut() = next;
                run(slot, self.rest, entry)
            }
        }
    };
    (@interrupt stop, $state:expr, $rest:ident) => { Step::Stopped($state) };
    (@interrupt ask, $state:expr, $rest:ident) => { Step::Waiting(Decision { state: $state, rest: $rest }) };
}

macro_rules! run_in {
    ($flow:ident, allocator = $allocator:expr, initial = $initial:expr, deltas = $deltas:expr $(,)?) => {{
        match $crate::storage::Slot::try_new_in($initial, $allocator) {
            Ok(slot) => Ok($flow::start(slot, $deltas)),
            Err(refusal) => Err(refusal),
        }
    }};
}

macro_rules! slot_policy {
    ($slot:expr, value = keep, allocation = keep) => { ($slot).take() };
    ($slot:expr, value = keep, allocation = release) => { ($slot).extract() };
    ($slot:expr, value = release, allocation = keep) => { ($slot).clear() };
    ($slot:expr, value = release, allocation = release) => { ($slot).dispose() };
}
