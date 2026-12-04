// Dependency-free analogue of FinalBody.Select. The application uses Bytes and serde_json.
#[derive(Debug, PartialEq)]
pub(crate) enum Body { Original(Vec<u8>), Rendered(Vec<u8>) }

#[derive(Debug, PartialEq)]
pub(crate) enum Stopped<E> {
    Missing(Vec<u8>),
    Declined { original: Vec<u8>, reason: E },
}

macro_rules! body_policy {
    ($name:ident, missing = $miss:ident, declined = $decline:ident) => {
        pub(crate) fn $name<C, E>(
            original: Vec<u8>, candidate: Option<C>, render: impl FnOnce(C) -> Result<Vec<u8>, E>,
        ) -> body_policy!(@result $miss $decline, E) {
            select! {
                source(original) as held;
                candidate(candidate) as replacement;
                apply(render(replacement));
                missing => body_policy!(@missing $miss $decline, held);
                declined(why) => body_policy!(@declined $miss $decline, held, why);
                ready(bytes) => body_policy!(@success $miss $decline, Body::Rendered(bytes));
            }
        }
    };
    (@result keep keep, $e:ty) => { Body };
    (@result $m:ident $d:ident, $e:ty) => { Result<Body, Stopped<$e>> };
    (@success keep keep, $body:expr) => { $body };
    (@success $m:ident $d:ident, $body:expr) => { Ok($body) };
    (@missing keep $d:ident, $value:expr) => { body_policy!(@success keep $d, Body::Original($value)) };
    (@missing stop $d:ident, $value:expr) => { Err(Stopped::Missing($value)) };
    (@declined $m:ident keep, $value:expr, $why:expr) => {{
        drop($why);
        body_policy!(@success $m keep, Body::Original($value))
    }};
    (@declined $m:ident stop, $value:expr, $why:expr) => {
        Err(Stopped::Declined { original: $value, reason: $why })
    };
}

body_policy!(prefer, missing = keep, declined = keep);
body_policy!(diagnose, missing = keep, declined = stop);
body_policy!(require_attempt, missing = stop, declined = keep);
body_policy!(require_render, missing = stop, declined = stop);
