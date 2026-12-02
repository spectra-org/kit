//! `select!`: waits for the first of several futures and runs its branch.
//!
//! ```ignore
//! select! {
//!     ev = rx.recv() => match ev { .. },
//!     Some(msg) = jobs.recv() => on_msg(msg),
//!     _ = sleep(d), if waiting => {}
//!     else => break,
//! }
//! ```
//! Every future is created; one whose `, if` condition is false is never
//! polled; a branch whose
//! pattern doesn't match its output is dropped and the others go on. With
//! every branch gone, `else` runs (none: a panic). The futures are dropped
//! before the branch body runs, so the body may use what they borrowed. The
//! polling starts at a different branch each time, so none starves. Bodies
//! may `break`, `continue`, `return` and `?` as if written in place. At most
//! eight branches.

#[macro_export]
macro_rules! select {
    ($($t:tt)*) => {
        $crate::__select_parse!(
            @b []
            @n [(__B0 0) (__B1 1) (__B2 2) (__B3 3) (__B4 4) (__B5 5) (__B6 6) (__B7 7)]
            @e []
            $($t)*
        )
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __select_parse {
    (@b [$($b:tt)*] @n [$($n:tt)*] @e [$($e:tt)*]) => {
        $crate::__select_emit!(@b [$($b)*] @e [$($e)*])
    };
    (@b [$($b:tt)*] @n [$($n:tt)*] @e [] , $($rest:tt)*) => {
        $crate::__select_parse!(@b [$($b)*] @n [$($n)*] @e [] $($rest)*)
    };
    (@b [$($b:tt)*] @n [$($n:tt)*] @e [] else => $body:expr $(,)?) => {
        $crate::__select_emit!(@b [$($b)*] @e [$body])
    };
    (@b [$($b:tt)*] @n [($id:ident $ix:tt) $($n:tt)*] @e []
        $p:pat = $f:expr, if $c:expr => $body:block $($rest:tt)*) => {
        $crate::__select_parse!(@b [$($b)* ($id $ix [$p] [$f] [$c] [$body])] @n [$($n)*] @e [] $($rest)*)
    };
    (@b [$($b:tt)*] @n [($id:ident $ix:tt) $($n:tt)*] @e []
        $p:pat = $f:expr => $body:block $($rest:tt)*) => {
        $crate::__select_parse!(@b [$($b)* ($id $ix [$p] [$f] [true] [$body])] @n [$($n)*] @e [] $($rest)*)
    };
    (@b [$($b:tt)*] @n [($id:ident $ix:tt) $($n:tt)*] @e []
        $p:pat = $f:expr, if $c:expr => $body:expr $(, $($rest:tt)*)?) => {
        $crate::__select_parse!(@b [$($b)* ($id $ix [$p] [$f] [$c] [$body])] @n [$($n)*] @e [] $($($rest)*)?)
    };
    (@b [$($b:tt)*] @n [($id:ident $ix:tt) $($n:tt)*] @e []
        $p:pat = $f:expr => $body:expr $(, $($rest:tt)*)?) => {
        $crate::__select_parse!(@b [$($b)* ($id $ix [$p] [$f] [true] [$body])] @n [$($n)*] @e [] $($($rest)*)?)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __select_emit {
    (@b [$( ($id:ident $ix:tt [$p:pat] [$f:expr] [$c:expr] [$body:expr]) )*] @e [$($e:expr)?]) => {{
        #[allow(non_camel_case_types, dead_code)]
        enum __Out<$($id,)*> { $($id($id),)* __Else }
        #[allow(unused_variables, irrefutable_let_patterns, non_snake_case, unused_mut, clippy::modulo_one)]
        let __out = {
            $( let mut $id = ::core::pin::pin!({ let __f = $f; if $c { ::core::option::Option::Some(__f) } else { ::core::option::Option::None } }); )*
            const __N: usize = [$($ix),*].len();
            loop {
                let __o = $crate::__poll_fn(|__cx| {
                    let __start = $crate::__select_start(__N);
                    let mut __any = false;
                    for __i in 0..__N {
                        match (__start + __i) % __N {
                            $( $ix => {
                                if let ::core::option::Option::Some(__f) = $id.as_mut().as_pin_mut() {
                                    __any = true;
                                    if let ::core::task::Poll::Ready(__v) = ::core::future::Future::poll(__f, __cx) {
                                        $id.set(::core::option::Option::None);
                                        return ::core::task::Poll::Ready(__Out::$id(__v));
                                    }
                                }
                            } )*
                            _ => {}
                        }
                    }
                    if __any {
                        ::core::task::Poll::Pending
                    } else {
                        ::core::task::Poll::Ready(__Out::__Else)
                    }
                })
                .await;
                match &__o {
                    $( __Out::$id(__v) => {
                        if let $p = __v {
                            break __o;
                        }
                    } )*
                    __Out::__Else => break __o,
                }
            }
        };
        #[allow(unreachable_patterns)]
        match __out {
            $( __Out::$id($p) => $body, )*
            __Out::__Else => $crate::__select_else!($($e)?),
            _ => ::core::unreachable!(),
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __select_else {
    () => {
        ::core::panic!("select!: every branch is disabled and there is no else branch")
    };
    ($e:expr) => {
        $e
    };
}
